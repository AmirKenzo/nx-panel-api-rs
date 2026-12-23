use std::time::Duration;

use reqwest::header::{
    ACCEPT, AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderValue, RETRY_AFTER, SET_COOKIE,
};
use reqwest::{Method, Url};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::error::{HttpStatusError, NxError, NxResult};
use crate::models::*;
use crate::query::Query;
use crate::secret::Secret;

mod access;
mod addon;
mod auth;
mod backup;
mod backup_schedule;
mod certificate;
mod ingress;
mod misc;
mod node;
mod params;
mod pool;
mod service;
mod settings;
mod subscription;
mod telemetry;
mod tunnel;
mod user;
mod user_access;
mod webhook;

pub use misc::{Login, Session};
pub use params::*;

pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
pub const DEFAULT_USER_AGENT: &str = concat!("nx-panel-api-rs/", env!("CARGO_PKG_VERSION"));
/// Largest page the panel serves.
pub const MAX_PAGE_SIZE: i64 = 1000;

const API_PREFIX: [&str; 2] = ["api", "v1"];
const DEFAULT_RATE_LIMIT_RETRIES: u32 = 2;
const DEFAULT_RETRY_AFTER: u64 = 2;
const MAX_RETRY_AFTER: u64 = 60;

/// Transport settings for [`build_http_client_with`].
#[derive(Clone, Debug)]
pub struct HttpOptions {
    /// Connect and read timeout.
    pub timeout: Duration,
    /// Verify TLS certificates. Turn it off only for a panel on a self-signed certificate.
    pub verify: bool,
    /// Proxy for every request, e.g. `socks5://127.0.0.1:1080`.
    pub proxy: Option<String>,
    pub user_agent: String,
}

impl Default for HttpOptions {
    fn default() -> Self {
        Self {
            timeout: REQUEST_TIMEOUT,
            verify: true,
            proxy: None,
            user_agent: DEFAULT_USER_AGENT.to_owned(),
        }
    }
}

/// Builds an HTTP client with the default [`HttpOptions`].
pub fn build_http_client() -> NxResult<reqwest::Client> {
    build_http_client_with(&HttpOptions::default())
}

/// Builds an HTTP client for [`NxClient::with_http`].
pub fn build_http_client_with(options: &HttpOptions) -> NxResult<reqwest::Client> {
    let mut headers = HeaderMap::new();
    headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
    let mut builder = reqwest::Client::builder()
        .default_headers(headers)
        .user_agent(&options.user_agent)
        .danger_accept_invalid_certs(!options.verify)
        .connect_timeout(options.timeout)
        .read_timeout(options.timeout)
        .redirect(reqwest::redirect::Policy::none());
    if let Some(proxy) = &options.proxy {
        builder = builder.proxy(reqwest::Proxy::all(proxy).map_err(NxError::transport)?);
    }
    builder.build().map_err(NxError::transport)
}

/// Client of one NX panel, acting with one API token. Clones share the connection pool.
#[derive(Clone)]
pub struct NxClient {
    base_url: Url,
    http: reqwest::Client,
    token: Option<Secret>,
    idempotency_key: Option<String>,
    rate_limit_retries: u32,
}

impl std::fmt::Debug for NxClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NxClient")
            .field("host", &self.base_url.host_str())
            .field("token", &self.token)
            .finish_non_exhaustive()
    }
}

impl NxClient {
    /// `base_url` is the panel's address with its base path, e.g.
    /// `https://panel.example.com:28431/secret-path`.
    pub fn new(base_url: &str, token: impl Into<Secret>) -> NxResult<Self> {
        Self::with_http(build_http_client()?, base_url, token)
    }

    pub fn with_http(
        http: reqwest::Client,
        base_url: &str,
        token: impl Into<Secret>,
    ) -> NxResult<Self> {
        Ok(Self::anonymous(http, base_url)?.with_token(token))
    }

    /// A client with no credential, for [`NxClient::login`] and the other public routes.
    pub fn anonymous(http: reqwest::Client, base_url: &str) -> NxResult<Self> {
        let mut base_url =
            Url::parse(base_url.trim()).map_err(|err| NxError::InvalidUrl(err.to_string()))?;
        if !matches!(base_url.scheme(), "http" | "https") {
            return Err(NxError::InvalidUrl("expected http:// or https://".into()));
        }
        base_url.set_query(None);
        base_url.set_fragment(None);
        Ok(Self {
            base_url,
            http,
            token: None,
            idempotency_key: None,
            rate_limit_retries: DEFAULT_RATE_LIMIT_RETRIES,
        })
    }

    pub fn with_token(&self, token: impl Into<Secret>) -> Self {
        Self {
            token: Some(token.into()),
            ..self.clone()
        }
    }

    /// A client whose writes carry this `Idempotency-Key`: repeating the same write within 24
    /// hours returns the first answer instead of running again. Use one key per write; the
    /// panel answers 409 when a key comes back with a different request.
    pub fn idempotent(&self, key: impl Into<String>) -> Self {
        Self {
            idempotency_key: Some(key.into()),
            ..self.clone()
        }
    }

    /// How often a `429` is waited out before it is returned as an error (default 2).
    pub fn with_rate_limit_retries(mut self, retries: u32) -> Self {
        self.rate_limit_retries = retries;
        self
    }

    pub fn base_url(&self) -> &str {
        self.base_url.as_str()
    }

    async fn send(
        &self,
        method: Method,
        segments: &[&str],
        query: &Query,
        body: Option<Payload>,
    ) -> NxResult<Response> {
        self.send_with(method, segments, query, body, &[]).await
    }

    async fn send_with(
        &self,
        method: Method,
        segments: &[&str],
        query: &Query,
        body: Option<Payload>,
        headers: &[(&'static str, &str)],
    ) -> NxResult<Response> {
        let segments = [&API_PREFIX, segments].concat();
        self.send_root(method, &segments, query, body, headers)
            .await
    }

    /// Sends to a path under the panel's base path, outside `/api/v1`.
    async fn send_root(
        &self,
        method: Method,
        segments: &[&str],
        query: &Query,
        body: Option<Payload>,
        headers: &[(&'static str, &str)],
    ) -> NxResult<Response> {
        let url = join(&self.base_url, segments, query)?;
        let path = format!("/{}", segments.join("/"));
        let mut all = HeaderMap::new();
        if let Some(token) = &self.token {
            let value = format!("Bearer {}", token.expose());
            all.insert(AUTHORIZATION, sensitive("authorization", &value)?);
        }
        if let Some(key) = &self.idempotency_key
            && method != Method::GET
        {
            all.insert("idempotency-key", sensitive("idempotency-key", key)?);
        }
        for (name, value) in headers {
            all.insert(*name, sensitive(name, value)?);
        }
        self.execute(method, url, path, all, body).await
    }

    async fn execute(
        &self,
        method: Method,
        url: Url,
        path: String,
        headers: HeaderMap,
        body: Option<Payload>,
    ) -> NxResult<Response> {
        let mut retries = self.rate_limit_retries;
        loop {
            let mut request = self
                .http
                .request(method.clone(), url.clone())
                .headers(headers.clone());
            if let Some(body) = &body {
                request = request
                    .header(CONTENT_TYPE, body.content_type)
                    .body(body.bytes.clone());
            }
            let response = request.send().await.map_err(NxError::transport)?;
            let status = response.status();
            let headers = response.headers().clone();
            let retry_after = headers
                .get(RETRY_AFTER)
                .and_then(|value| value.to_str().ok()?.trim().parse::<u64>().ok());
            if status.as_u16() == 429 && retries > 0 {
                retries -= 1;
                let wait = retry_after
                    .unwrap_or(DEFAULT_RETRY_AFTER)
                    .min(MAX_RETRY_AFTER);
                tokio::time::sleep(Duration::from_secs(wait)).await;
                continue;
            }
            let body = response.bytes().await.map_err(NxError::transport)?.to_vec();
            if !status.is_success() {
                return Err(NxError::Status(HttpStatusError {
                    status: status.as_u16(),
                    method: method.to_string(),
                    path,
                    body: String::from_utf8_lossy(&body).into_owned(),
                    retry_after,
                }));
            }
            return Ok(Response {
                path,
                headers,
                body,
            });
        }
    }

    /// Calls any route by hand, e.g. one newer than this crate. `path` is relative to `/api/v1`.
    pub async fn request<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        query: &Query,
        body: Option<&Value>,
    ) -> NxResult<T> {
        let segments: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
        let body = body.map(json_body).transpose()?;
        self.send(method, &segments, query, body).await?.decode()
    }
}

fn join(base: &Url, segments: &[&str], query: &Query) -> NxResult<Url> {
    let mut url = base.clone();
    url.path_segments_mut()
        .map_err(|()| NxError::InvalidUrl("the address cannot carry a path".into()))?
        .pop_if_empty()
        .extend(segments);
    if !query.is_empty() {
        url.query_pairs_mut().extend_pairs(query.pairs());
    }
    Ok(url)
}

fn sensitive(name: &'static str, value: &str) -> NxResult<HeaderValue> {
    let mut value = HeaderValue::from_str(value).map_err(|_| NxError::InvalidHeader(name))?;
    value.set_sensitive(true);
    Ok(value)
}

struct Payload {
    content_type: &'static str,
    bytes: Vec<u8>,
}

fn json_body(value: &(impl Serialize + ?Sized)) -> NxResult<Payload> {
    Ok(Payload {
        content_type: "application/json",
        bytes: serde_json::to_vec(value).map_err(NxError::Encode)?,
    })
}

struct Response {
    path: String,
    headers: HeaderMap,
    body: Vec<u8>,
}

impl Response {
    fn decode<T: DeserializeOwned>(self) -> NxResult<T> {
        let body = if self.body.is_empty() {
            b"null".as_slice()
        } else {
            &self.body
        };
        serde_json::from_slice(body).map_err(|source| NxError::Decode {
            source,
            body: Secret::new(String::from_utf8_lossy(&self.body)),
            path: self.path,
        })
    }

    /// Reads a list the panel may answer bare or in its paging envelope.
    fn decode_list<T: DeserializeOwned>(self) -> NxResult<Vec<T>> {
        if self.body.trim_ascii_start().starts_with(b"{") {
            return Ok(self.decode::<Page<T>>()?.items);
        }
        Ok(self.decode::<Option<Vec<T>>>()?.unwrap_or_default())
    }

    fn text(self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

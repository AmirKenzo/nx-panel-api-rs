use super::*;

const SESSION_COOKIE: &str = "nx_session=";

/// An admin login. Its client reaches the routes that are closed to API tokens.
#[derive(Clone, Debug)]
pub struct Session {
    pub client: NxClient,
    pub me: Me,
}

#[derive(Clone, Debug)]
pub enum Login {
    Session(Box<Session>),
    /// The account has two-factor authentication: finish with [`NxClient::login_mfa`].
    MfaRequired(MfaPending),
}

impl NxClient {
    fn session(&self, response: Response) -> NxResult<Session> {
        let token = response
            .headers
            .get_all(SET_COOKIE)
            .iter()
            .filter_map(|value| value.to_str().ok()?.strip_prefix(SESSION_COOKIE))
            .filter_map(|rest| rest.split(';').next())
            .find(|token| !token.is_empty())
            .map(Secret::new)
            .ok_or(NxError::NoSession)?;
        Ok(Session {
            client: self.with_token(token),
            me: response.decode()?,
        })
    }

    /// Log in with an admin's password. `remember` asks for the 30-day session.
    ///
    /// `POST /login`
    pub async fn login(&self, username: &str, password: &str, remember: bool) -> NxResult<Login> {
        let body = json!({ "username": username, "password": password, "remember": remember });
        let response = self
            .send(
                Method::POST,
                &["login"],
                &Query::new(),
                Some(json_body(&body)?),
            )
            .await?;
        let pending: MfaPending = serde_json::from_slice(&response.body).unwrap_or_default();
        if pending.mfa_required {
            return Ok(Login::MfaRequired(pending));
        }
        self.session(response)
            .map(|session| Login::Session(Box::new(session)))
    }

    /// Finish a login with an authenticator or recovery code.
    ///
    /// `POST /login/mfa`
    pub async fn login_mfa(&self, pending: &MfaPending, code: &str) -> NxResult<Session> {
        let body = json!({ "pending": pending.pending, "code": code });
        let response = self
            .send(
                Method::POST,
                &["login", "mfa"],
                &Query::new(),
                Some(json_body(&body)?),
            )
            .await?;
        self.session(response)
    }

    /// End the client's own session.
    ///
    /// `POST /logout`
    pub async fn logout(&self) -> NxResult<()> {
        self.send(Method::POST, &["logout"], &Query::new(), None)
            .await
            .map(|_| ())
    }

    /// Traffic over time of a `user`, `inbound`, `outbound`, `endpoint` or `node`, by its name
    /// or tag.
    ///
    /// `GET /stats`
    pub async fn get_stats(
        &self,
        resource: &str,
        tag: &str,
        window: Window,
        node_id: Option<i64>,
    ) -> NxResult<StatsSeries> {
        let query = window
            .query()
            .set("resource", resource)
            .set("tag", tag)
            .opt("nodeId", node_id);
        self.send(Method::GET, &["stats"], &query, None)
            .await?
            .decode()
    }

    /// Read the admin audit log, newest first.
    ///
    /// `GET /changes`
    pub async fn get_changes(&self, params: &GetChangesParams) -> NxResult<Page<Change>> {
        self.send(Method::GET, &["changes"], &params.query(), None)
            .await?
            .decode()
    }

    /// The panel's own OpenAPI document.
    ///
    /// `GET /api/openapi.json`, outside `/api/v1`
    pub async fn get_openapi(&self) -> NxResult<Value> {
        self.send_root(
            Method::GET,
            &["api", "openapi.json"],
            &Query::new(),
            None,
            &[],
        )
        .await?
        .decode()
    }

    /// The panel's own OpenAPI document, as YAML.
    ///
    /// `GET /api/openapi.yaml`, outside `/api/v1`
    pub async fn get_openapi_yaml(&self) -> NxResult<String> {
        self.send_root(
            Method::GET,
            &["api", "openapi.yaml"],
            &Query::new(),
            None,
            &[],
        )
        .await
        .map(Response::text)
    }

    /// The logo image of the page's branding.
    ///
    /// `GET /branding/logo`
    pub async fn get_branding_logo(&self) -> NxResult<Vec<u8>> {
        self.send(Method::GET, &["branding", "logo"], &Query::new(), None)
            .await
            .map(|response| response.body)
    }

    /// The favicon of the page's branding.
    ///
    /// `GET /branding/favicon`
    pub async fn get_branding_favicon(&self) -> NxResult<Vec<u8>> {
        self.send(Method::GET, &["branding", "favicon"], &Query::new(), None)
            .await
            .map(|response| response.body)
    }

    /// The calling addon's certificate, or `None` while it still has the SHA-256 `known`.
    ///
    /// `GET /addons/self/certificate`
    pub async fn get_own_addon_certificate(
        &self,
        known: Option<&str>,
    ) -> NxResult<Option<AddonCertificate>> {
        let etag = known.map(|sha256| format!("\"{sha256}\""));
        let headers: Vec<_> = etag
            .iter()
            .map(|etag| ("if-none-match", etag.as_str()))
            .collect();
        let answer = self
            .send_with(
                Method::GET,
                &["addons", "self", "certificate"],
                &Query::new(),
                None,
                &headers,
            )
            .await;
        match answer {
            Err(err) if err.is_status(304) => Ok(None),
            answer => answer?.decode().map(Some),
        }
    }

    /// The certificate of an addon that is not registered yet, by its claim code.
    ///
    /// `POST /addons/self/certificate/claim`
    pub async fn claim_addon_certificate(
        &self,
        slug: &str,
        claim_code: &str,
    ) -> NxResult<AddonCertificate> {
        let body = json!({ "slug": slug, "claimCode": claim_code });
        self.send(
            Method::POST,
            &["addons", "self", "certificate", "claim"],
            &Query::new(),
            Some(json_body(&body)?),
        )
        .await?
        .decode()
    }

    /// Prometheus metrics.
    ///
    /// `GET /metrics`, outside `/api/v1`
    pub async fn get_metrics(&self) -> NxResult<String> {
        self.send_root(Method::GET, &["metrics"], &Query::new(), None, &[])
            .await
            .map(Response::text)
    }

    /// The node install script.
    ///
    /// `GET /install-node.sh`, outside `/api/v1`
    pub async fn get_node_install_script(&self) -> NxResult<String> {
        self.send_root(Method::GET, &["install-node.sh"], &Query::new(), None, &[])
            .await
            .map(Response::text)
    }

    /// The panel's client CA as PEM. Spends the single-use install token.
    ///
    /// `GET /install/ca`, outside `/api/v1`
    pub async fn get_install_ca(&self, token: &str) -> NxResult<String> {
        let query = Query::new().set("token", token);
        self.send_root(Method::GET, &["install", "ca"], &query, None, &[])
            .await
            .map(Response::text)
    }

    /// The node binary staged on the panel, for `amd64` or `arm64`.
    ///
    /// `GET /install/node-binary`, outside `/api/v1`
    pub async fn get_node_binary(&self, arch: Option<&str>) -> NxResult<Vec<u8>> {
        let query = Query::new().opt("arch", arch);
        self.send_root(Method::GET, &["install", "node-binary"], &query, None, &[])
            .await
            .map(|response| response.body)
    }

    /// One JSON-RPC message to the panel's MCP server. The token must name the `mcp:use` scope.
    ///
    /// `POST /mcp`
    pub async fn call_mcp(&self, message: &Value, toolsets: Option<&str>) -> NxResult<Value> {
        self.send(
            Method::POST,
            &["mcp"],
            &Query::new().opt("toolsets", toolsets),
            Some(json_body(message)?),
        )
        .await?
        .decode()
    }

    /// What the OAuth consent page shows. Needs an admin login, not a token.
    ///
    /// `GET /oauth/authorize`
    pub async fn get_oauth_consent(&self, request: &OauthRequest) -> NxResult<OauthConsent> {
        let query = Query::new()
            .set("response_type", "code")
            .set("client_id", &request.client_id)
            .set("redirect_uri", &request.redirect_uri)
            .set("code_challenge", &request.code_challenge)
            .set("code_challenge_method", "S256")
            .set("state", &request.state)
            .set("scope", &request.scope)
            .set("resource", &request.resource);
        self.send(Method::GET, &["oauth", "authorize"], &query, None)
            .await?
            .decode()
    }

    /// Answer the OAuth consent. Needs an admin login, not a token.
    ///
    /// `POST /oauth/authorize`
    pub async fn answer_oauth_consent(
        &self,
        request: &OauthRequest,
        answer: &OauthAnswer,
    ) -> NxResult<OauthRedirect> {
        let body = json!({
            "response_type": "code",
            "client_id": request.client_id,
            "redirect_uri": request.redirect_uri,
            "code_challenge": request.code_challenge,
            "code_challenge_method": "S256",
            "state": request.state,
            "scope": request.scope,
            "resource": request.resource,
            "approve": answer.approve,
            "scopes": answer.scopes,
            "lifetime": answer.lifetime,
        });
        self.send(
            Method::POST,
            &["oauth", "authorize"],
            &Query::new(),
            Some(json_body(&body)?),
        )
        .await?
        .decode()
    }

    /// Screenshot of a catalogue theme, as PNG.
    ///
    /// `GET /sub-themes/catalog/previews/{name}`
    pub async fn get_sub_theme_preview(&self, name: &str) -> NxResult<Vec<u8>> {
        self.send(
            Method::GET,
            &["sub-themes", "catalog", "previews", name],
            &Query::new(),
            None,
        )
        .await
        .map(|response| response.body)
    }
}

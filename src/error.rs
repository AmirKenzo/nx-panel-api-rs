use std::fmt;

use crate::secret::Secret;

/// A non-2xx answer. `path` leaves out the panel address, whose base path is private.
#[derive(Clone, PartialEq, Eq)]
pub struct HttpStatusError {
    pub status: u16,
    pub method: String,
    pub path: String,
    pub body: String,
    /// Seconds from the `Retry-After` header.
    pub retry_after: Option<u64>,
}

impl HttpStatusError {
    /// The panel's own `error` text, when the body carries one.
    pub fn message(&self) -> Option<String> {
        self.json()?.get("error")?.as_str().map(str::to_owned)
    }

    fn json(&self) -> Option<serde_json::Value> {
        serde_json::from_str(&self.body).ok()
    }
}

impl fmt::Display for HttpStatusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "panel answered {} to {} {}",
            self.status, self.method, self.path
        )?;
        if let Some(message) = self.message() {
            write!(f, ": {message}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for HttpStatusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpStatusError")
            .field("status", &self.status)
            .field("method", &self.method)
            .field("path", &self.path)
            .field("body_len", &self.body.len())
            .field("retry_after", &self.retry_after)
            .finish()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum NxError {
    #[error("{0}")]
    Status(HttpStatusError),
    #[error("panel request failed: {0}")]
    Transport(#[source] reqwest::Error),
    #[error("invalid panel response for {path}: {source}")]
    Decode {
        path: String,
        #[source]
        source: serde_json::Error,
        body: Secret,
    },
    #[error("request body could not be encoded: {0}")]
    Encode(#[source] serde_json::Error),
    #[error("invalid panel url: {0}")]
    InvalidUrl(String),
    #[error("the panel answered the login without a session")]
    NoSession,
    #[error("value of header {0:?} is not a valid header value")]
    InvalidHeader(&'static str),
}

impl NxError {
    pub(crate) fn transport(err: reqwest::Error) -> Self {
        Self::Transport(err.without_url())
    }

    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Status(err) => Some(err.status),
            _ => None,
        }
    }

    pub fn is_status(&self, status: u16) -> bool {
        self.status() == Some(status)
    }

    /// The token is unknown, expired or deleted.
    pub fn is_unauthorized(&self) -> bool {
        self.is_status(401)
    }

    /// A licence or role cap refused the write.
    pub fn is_over_cap(&self) -> bool {
        self.is_status(402)
    }

    /// The token's scopes or its admin do not allow the call.
    pub fn is_forbidden(&self) -> bool {
        self.is_status(403)
    }

    pub fn is_not_found(&self) -> bool {
        self.is_status(404)
    }

    pub fn is_rate_limited(&self) -> bool {
        self.is_status(429)
    }

    /// The first request under this idempotency key is still running; retry with the same key.
    pub fn is_in_progress(&self) -> bool {
        match self {
            Self::Status(err) if err.status == 409 => err
                .json()
                .and_then(|body| body.get("inProgress")?.as_bool())
                .unwrap_or(false),
            _ => false,
        }
    }

    /// The write may have reached the panel although no usable answer came back.
    pub fn is_outcome_unknown(&self) -> bool {
        match self {
            Self::Status(err) => err.status >= 500,
            Self::Transport(err) => !err.is_connect() && !err.is_builder(),
            Self::Decode { .. } => true,
            _ => false,
        }
    }
}

pub type NxResult<T> = Result<T, NxError>;

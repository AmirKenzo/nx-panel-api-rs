use super::*;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SentDocument {
    pub sent: bool,
    pub name: String,
    pub size: i64,
}

/// The authorization request an AI client sent the browser with.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct OauthRequest {
    pub client_id: String,
    pub redirect_uri: String,
    pub code_challenge: String,
    pub state: String,
    pub scope: String,
    pub resource: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OauthConsent {
    pub client: OauthClient,
    pub resource: String,
    pub account: String,
    #[serde(deserialize_with = "null_default")]
    pub scopes: Vec<OauthScope>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct OauthClient {
    pub id: String,
    pub name: String,
    pub metadata: bool,
    pub document_host: String,
    pub redirect_host: String,
    pub loopback: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OauthScope {
    pub scope: String,
    pub default: bool,
}

/// The account's answer to an [`OauthRequest`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct OauthAnswer {
    pub approve: bool,
    pub scopes: Vec<String>,
    /// One of `1d`, `30d`, `90d`, `none`.
    pub lifetime: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OauthRedirect {
    pub redirect: Secret,
}

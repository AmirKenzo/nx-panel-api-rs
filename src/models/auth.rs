use super::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SetupState {
    pub required: bool,
    pub version: String,
    pub defaults: Option<SetupStateDefaults>,
    #[serde(deserialize_with = "null_default")]
    pub host_addresses: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub suggested_sans: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupInput {
    pub token: Secret,
    pub username: String,
    pub password: Secret,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listen_ip: Option<String>,
    pub listen_port: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub basepath: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_basepath: Option<String>,
    /// One of `self_signed`, `none`.
    pub tls_mode: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cert_sans: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Me {
    pub id: i64,
    pub username: String,
    pub role: String,
    /// One of `sudo`, `admin`, `resale`.
    pub base: String,
    pub owner: bool,
    pub token: bool,
    pub totp_enabled: bool,
    #[serde(deserialize_with = "null_default")]
    pub scopes: Vec<String>,
    pub dashboard_tiles: Option<String>,
    pub timezone: String,
    pub listen_pinned: bool,
    pub volume: i64,
    pub used: i64,
    /// One of empty, `weekly`, `monthly`, `yearly`.
    pub period: String,
    pub period_day: i64,
    pub period_start: i64,
    pub expiry: i64,
    pub user_limit: i64,
    pub users: i64,
    pub blocked: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MfaPending {
    pub mfa_required: bool,
    pub pending: Secret,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SsoButton {
    pub id: i64,
    pub kind: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AdminSession {
    pub id: i64,
    pub admin_id: i64,
    pub ip: String,
    pub user_agent: String,
    pub remember: bool,
    pub created_at: i64,
    pub last_seen_at: i64,
    pub expires_at: i64,
    pub current: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SetupStateDefaults {
    pub username: String,
    pub listen_ip: String,
    pub listen_port: String,
    pub listen_pinned: bool,
    pub basepath: String,
    pub sub_basepath: String,
    /// One of `self_signed`, `none`.
    pub tls_mode: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RunSetupResult {
    pub status: String,
    pub url: String,
    pub restart: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TwoFactorState {
    pub enabled: bool,
    pub enabled_at: i64,
    pub recovery_codes_left: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StartMyTotpResult {
    pub secret: Secret,
    pub uri: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ConfirmTotpResult {
    pub enabled: bool,
    #[serde(deserialize_with = "null_default")]
    pub recovery_codes: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ReplaceMyRecoveryCodesResult {
    #[serde(deserialize_with = "null_default")]
    pub recovery_codes: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ConfirmMySessionResult {
    pub confirmed_at: i64,
    pub until: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DashboardTiles {
    pub value: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OidcButtons {
    #[serde(deserialize_with = "null_default")]
    pub providers: Vec<SsoButton>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartOidcLoginRequest {
    pub provider: i64,
    pub redirect_uri: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remember: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OidcRedirect {
    pub url: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MyOidc {
    #[serde(deserialize_with = "null_default")]
    pub providers: Vec<SsoButton>,
    #[serde(deserialize_with = "null_default")]
    pub links: Vec<SsoLink>,
}

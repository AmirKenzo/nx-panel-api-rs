use super::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Role {
    pub id: i64,
    pub name: String,
    /// One of `sudo`, `admin`, `resale`.
    pub base: String,
    pub builtin: bool,
    pub description: String,
    #[serde(deserialize_with = "null_default")]
    pub scopes: Vec<String>,
    pub user_limit: i64,
    pub max_device_limit: i64,
    pub max_duration: i64,
    pub admins: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Writable half of [`Role`].
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// One of `sudo`, `admin`, `resale`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_device_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_duration: Option<i64>,
}

impl From<Role> for RoleInput {
    fn from(value: Role) -> Self {
        Self {
            name: Some(value.name),
            base: Some(value.base),
            description: Some(value.description),
            scopes: Some(value.scopes),
            user_limit: Some(value.user_limit),
            max_device_limit: Some(value.max_device_limit),
            max_duration: Some(value.max_duration),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Admin {
    pub id: i64,
    pub username: String,
    pub role: String,
    pub volume: i64,
    /// One of empty, `weekly`, `monthly`, `yearly`.
    pub period: String,
    pub period_day: i64,
    pub expiry: i64,
    pub user_limit: i64,
    pub users_read_only: bool,
    pub plans_only: bool,
    #[serde(deserialize_with = "null_default")]
    pub plan_ids: Vec<i64>,
    pub templates_only: bool,
    #[serde(deserialize_with = "null_default")]
    pub template_ids: Vec<i64>,
    pub sub_domain: String,
    pub branding_id: i64,
    pub used: i64,
    pub users: i64,
    /// One of `sudo`, `admin`, `resale`.
    pub base: String,
    pub last_login: i64,
    pub last_login_ip: String,
    pub totp_enabled_at: i64,
    pub is_owner: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddonRef {
    pub id: i64,
    pub name: String,
    pub signed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ApiToken {
    pub id: i64,
    pub token: Secret,
    pub desc: String,
    /// One of `sudo`, `admin`, `resale`.
    pub role: String,
    pub admin_id: i64,
    pub owner: String,
    #[serde(deserialize_with = "null_default")]
    pub scopes: Vec<String>,
    pub addon: String,
    pub rate_limit: i64,
    pub expiry: i64,
    pub last_used_at: i64,
    pub last_used_ip: String,
    pub created_at: i64,
    pub managed_by: Option<AddonRef>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Change {
    pub id: i64,
    pub date_time: i64,
    pub actor: String,
    pub key: String,
    pub action: String,
    pub via: String,
    pub obj: Value,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct OauthGrant {
    pub id: i64,
    pub admin_id: i64,
    pub username: String,
    pub client_name: String,
    pub client_id: String,
    pub redirect_host: String,
    #[serde(deserialize_with = "null_default")]
    pub scopes: Vec<String>,
    pub created_at: i64,
    pub expires_at: i64,
    pub last_used_at: i64,
    pub last_used_ip: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct IpBan {
    pub id: i64,
    pub prefix: String,
    pub reason: String,
    /// One of `auto`, `manual`.
    pub source: String,
    pub created_by: String,
    pub created_at: i64,
    pub expires_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct InstallToken {
    pub id: i64,
    /// One of `node_install`, `api`.
    pub kind: String,
    pub token: Secret,
    pub desc: String,
    /// One of `sudo`, `admin`, `resale`.
    pub role: String,
    pub scopes: String,
    pub used_at: Option<i64>,
    pub expiry: i64,
    pub created_at: i64,
    pub pin: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AdminSubDomains {
    #[serde(deserialize_with = "null_default")]
    pub domains: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub bound: Vec<String>,
    pub current: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAdminRequest {
    pub username: String,
    pub password: Secret,
    /// One of `sudo`, `admin`, `resale`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<i64>,
    /// One of empty, `weekly`, `monthly`, `yearly`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_day: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub templates_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_ids: Option<Vec<i64>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAdminRequest {
    pub username: String,
    /// One of `sudo`, `admin`, `resale`.
    pub role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<i64>,
    /// One of empty, `weekly`, `monthly`, `yearly`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_day: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub templates_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_ids: Option<Vec<i64>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AdminUpdated {
    pub id: i64,
    pub username: String,
    pub role: String,
    pub volume: i64,
    /// One of empty, `weekly`, `monthly`, `yearly`.
    pub period: String,
    pub period_day: i64,
    pub expiry: i64,
    pub user_limit: i64,
    pub users_read_only: bool,
    pub plans_only: bool,
    #[serde(deserialize_with = "null_default")]
    pub plan_ids: Vec<i64>,
    pub templates_only: bool,
    #[serde(deserialize_with = "null_default")]
    pub template_ids: Vec<i64>,
    pub sub_domain: String,
    pub branding_id: i64,
    pub used: i64,
    pub users: i64,
    /// One of `sudo`, `admin`, `resale`.
    pub base: String,
    pub last_login: i64,
    pub last_login_ip: String,
    pub totp_enabled_at: i64,
    pub is_owner: bool,
    pub created_at: i64,
    pub updated_at: i64,
    pub narrowed: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Scopes {
    #[serde(deserialize_with = "null_default")]
    pub scopes: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub routes: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTokenRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
    /// One of `sudo`, `admin`, `resale`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admin_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct CreateNodeInstallTokenRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeleteChangesResult {
    pub deleted: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChangeFacets {
    #[serde(deserialize_with = "null_default")]
    pub actors: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub keys: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub actions: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub vias: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct CreateBanRequest {
    pub prefix: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hours: Option<i64>,
}

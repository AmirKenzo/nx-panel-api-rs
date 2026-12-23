use super::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Addon {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub version: String,
    pub publisher: String,
    pub base_url: String,
    pub entry_url: String,
    pub health_path: String,
    pub signed: bool,
    pub signed_by: String,
    /// One of `nx`, `developer`, `development`, empty.
    pub signed_by_kind: String,
    /// One of `registered`, `suspended`, `unhealthy`.
    pub state: String,
    pub health_at: i64,
    pub needs_migration: bool,
    pub health_failures: i64,
    pub last_error: String,
    pub manifest_at: i64,
    pub pending: Option<AddonPending>,
    pub token_id: i64,
    pub subscriber_id: i64,
    pub certificate_id: Option<i64>,
    pub local: bool,
    pub pinned_cert_sha256: String,
    pub registered_at: i64,
    pub updated_at: i64,
    #[serde(deserialize_with = "null_default")]
    pub purposes: BTreeMap<String, String>,
    pub token: Option<AddonTokenInfo>,
    pub webhook: Option<AddonWebhookInfo>,
    pub credentials: Option<AddonCredentials>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddonInput {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    pub base_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<AddonInputToken>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<AddonInputWebhook>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AddonConsent {
    pub base_url: String,
    pub digest: String,
    pub slug: String,
    pub name: String,
    pub version: String,
    pub publisher: String,
    pub signed_by: String,
    /// One of `nx`, `developer`, `development`.
    pub signed_by_kind: String,
    /// One of `official`, `verified`, `unofficial`, empty.
    pub tier: String,
    #[serde(deserialize_with = "null_default")]
    pub scopes: Vec<AddonConsentScope>,
    pub rate_limit: i64,
    #[serde(deserialize_with = "null_default")]
    pub events: Vec<AddonConsentEvent>,
    pub webhook_url: String,
    pub setup_url: String,
    pub health_url: String,
    pub entry_url: String,
    pub cert_sha256: String,
    pub cert_not_after: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AddonDirectory {
    pub url: String,
    pub source: String,
    pub default: bool,
    pub check_enabled: bool,
    pub site: String,
    pub generated_at: i64,
    pub fetched_at: i64,
    pub checked_at: i64,
    pub error: String,
    pub updates: i64,
    #[serde(deserialize_with = "null_default")]
    pub addons: Vec<AddonDirectoryEntry>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddonInstallOption {
    pub key: String,
    /// One of `string`, `secret`, `password`, `number`, `port`, `bool`, `choice`, `url`, `path`.
    pub r#type: String,
    #[serde(deserialize_with = "null_default")]
    pub label: BTreeMap<String, String>,
    #[serde(deserialize_with = "null_default")]
    pub help: BTreeMap<String, String>,
    pub default: Value,
    pub required: bool,
    #[serde(deserialize_with = "null_default")]
    pub choices: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub when: BTreeMap<String, String>,
    pub env: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AddonInstallPlan {
    pub entry: AddonDirectoryEntry,
    #[serde(deserialize_with = "null_default")]
    pub options: Vec<AddonInstallOption>,
    /// One of `script`, `docker`, `compose`.
    #[serde(deserialize_with = "null_default")]
    pub methods: Vec<String>,
    pub panel_url: String,
    /// One of `claim`, `manual`.
    pub registration: String,
    pub automatic: bool,
    pub automatic_reason: String,
    pub local: bool,
    pub local_reason: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddonSsh {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_host: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_port: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_user: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<Secret>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_key: Option<Secret>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passphrase: Option<Secret>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub install_key: Option<bool>,
    /// One of `upload`, `host`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AddonSettings {
    pub slug: String,
    pub version: String,
    #[serde(deserialize_with = "null_default")]
    pub options: Vec<AddonInstallOption>,
    pub https_option: String,
    pub registered: bool,
    pub base_url: String,
    pub certificate_id: Option<i64>,
    pub local: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddonJob {
    pub id: String,
    pub addon: String,
    /// One of `install`, `update`, `uninstall`, `settings`.
    pub action: String,
    /// One of `running`, `done`, `error`.
    pub status: String,
    pub message: String,
    pub started: i64,
    pub finished: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AddonHost {
    pub id: i64,
    pub slug: String,
    /// One of `ssh`, `local`.
    pub kind: String,
    pub may_move_local: bool,
    pub host: String,
    pub port: i64,
    pub user: String,
    pub key_installed: bool,
    pub method: String,
    pub version: String,
    pub installed_at: i64,
    pub updated_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AddonInstall {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub version: String,
    /// One of `script`, `docker`, `compose`.
    pub method: String,
    pub base_url: String,
    pub signed: bool,
    pub created_at: i64,
    pub expires_at: i64,
    pub checked_at: i64,
    pub last_error: String,
    pub certificate_id: Option<i64>,
    pub local: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AddonCertificate {
    pub certificate: String,
    pub key: Secret,
    pub not_after: i64,
    pub sha256: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddonInstallCreated {
    pub install: AddonInstall,
    pub command: String,
    pub secret: bool,
    /// One of `claim`, `manual`.
    pub registration: String,
    pub job: Option<AddonJob>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddonInstallCheck {
    pub ready: bool,
    pub reason: String,
    pub consent: Option<AddonConsent>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AddonDirectoryEntry {
    pub slug: String,
    /// One of `official`, `verified`, `unofficial`.
    pub tier: String,
    pub repo: String,
    pub developer: String,
    pub featured: bool,
    pub name: String,
    pub version: String,
    pub publisher: String,
    #[serde(deserialize_with = "null_default")]
    pub description: BTreeMap<String, String>,
    pub license: String,
    pub paid: bool,
    pub docs: String,
    pub requires_panel: String,
    pub compatible: bool,
    #[serde(deserialize_with = "null_default")]
    pub scopes: Vec<AddonDirectoryEntryScope>,
    #[serde(deserialize_with = "null_default")]
    pub events: Vec<String>,
    pub docker: bool,
    #[serde(deserialize_with = "null_default")]
    pub platforms: Vec<String>,
    pub options: i64,
    pub install_script: bool,
    pub release: Option<AddonDirectoryEntryRelease>,
    pub stale: bool,
    pub error: String,
    /// One of `nx`, `developer`, `development`, `unknown`, `none`.
    pub signed_by: String,
    pub page: String,
    pub registered: Option<AddonDirectoryEntryRegistered>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AddonPending {
    pub digest: String,
    pub version: String,
    #[serde(deserialize_with = "null_default")]
    pub scopes: Vec<AddonPendingScope>,
    #[serde(deserialize_with = "null_default")]
    pub events: Vec<AddonPendingEvent>,
    pub rate_limit: i64,
    pub new_grant: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddonPendingScope {
    pub scope: String,
    pub purpose: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddonPendingEvent {
    pub name: String,
    pub description: String,
    pub scope: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AddonTokenInfo {
    pub id: i64,
    #[serde(deserialize_with = "null_default")]
    pub scopes: Vec<String>,
    pub last_used_at: i64,
    pub last_used_ip: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddonWebhookInfo {
    pub id: i64,
    pub url: String,
    #[serde(deserialize_with = "null_default")]
    pub events: Vec<String>,
    pub enabled: bool,
    pub failures: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddonCredentials {
    pub token: Secret,
    pub secret: Secret,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct AddonInputToken {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct AddonInputWebhook {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddonConsentScope {
    pub scope: String,
    pub purpose: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddonConsentEvent {
    pub name: String,
    pub description: String,
    pub scope: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddonDirectoryEntryScope {
    pub scope: String,
    pub purpose: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AddonDirectoryEntryRelease {
    pub tag: String,
    pub published_at: String,
    pub url: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddonDirectoryEntryRegistered {
    pub id: i64,
    pub version: String,
    pub update: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeAddonSettingsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_host: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_port: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_user: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<Secret>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_key: Option<Secret>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passphrase: Option<Secret>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub install_key: Option<bool>,
    /// One of `upload`, `host`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answers: Option<Extra>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAddonInstallRequest {
    pub slug: String,
    /// One of `script`, `docker`, `compose`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    pub base_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub panel_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answers: Option<Extra>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh: Option<AddonSsh>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate_id: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddonJobLog {
    pub job: Option<AddonJob>,
    #[serde(deserialize_with = "null_default")]
    pub lines: Vec<String>,
    pub cursor: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UninstallAddonRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_host: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_port: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_user: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<Secret>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_key: Option<Secret>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passphrase: Option<Secret>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub install_key: Option<bool>,
    /// One of `upload`, `host`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purge: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterAddonInstallRequest {
    pub digest: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cert_sha256: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterAddonRequest {
    pub url: String,
    pub claim_code: String,
    pub digest: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cert_sha256: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AddonServedCertificate {
    pub trusted: bool,
    pub local: bool,
    pub sha256: String,
    pub not_after: i64,
    pub pinned: String,
    pub error: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CheckAddonResult {
    /// One of `same`, `applied`, `pending`.
    pub result: String,
    pub addon: Addon,
}

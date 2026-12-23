use super::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SubThemeCatalog {
    pub dir: String,
    pub source: String,
    pub catalog_default: String,
    pub fetched: bool,
    pub fetched_at: String,
    pub build: String,
    pub commit: String,
    pub generated_at: i64,
    #[serde(deserialize_with = "null_default")]
    pub skipped: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub themes: Vec<SubThemeListing>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SubThemeListing {
    pub name: String,
    pub version: String,
    #[serde(deserialize_with = "null_default")]
    pub title: BTreeMap<String, String>,
    #[serde(deserialize_with = "null_default")]
    pub description: BTreeMap<String, String>,
    pub author: Option<SubThemeAuthor>,
    pub panel_min: String,
    pub preview: String,
    pub archive: String,
    pub sha256: String,
    pub size: i64,
    pub files: i64,
    /// One of `available`, `installed`, `update`, `taken`, `removed`.
    pub state: String,
    pub installed_version: String,
    pub needs_panel: bool,
    #[serde(deserialize_with = "null_default")]
    pub in_use: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub edited: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LicenseView {
    #[serde(deserialize_with = "null_default")]
    pub usage: Vec<Extra>,
    #[serde(deserialize_with = "null_default")]
    pub free: Extra,
    #[serde(deserialize_with = "null_default")]
    pub checkout: Extra,
    /// One of `verified`, `unverifiable`, `unreachable`, `none`.
    pub recheck: String,
    pub contributor: Option<ContributorKey>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Setting {
    pub id: i64,
    pub key: String,
    pub value: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PanelAddress {
    /// One of `http`, `https`.
    pub scheme: String,
    pub port: String,
    pub domain: String,
    pub basepath: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PanelInfo {
    pub version: String,
    pub go_version: String,
    pub uptime: i64,
    pub arch: String,
    pub setup: String,
    pub num_cpu: i64,
    pub num_goroutine: i64,
    pub mem_alloc: i64,
    pub mem_sys: i64,
    pub sys_mem_total: i64,
    pub sys_mem_used: i64,
    pub load_avg_1: f64,
    pub disk_total: i64,
    pub disk_used: i64,
    pub db_driver: String,
    pub db_size: i64,
    pub db_usage_rows: i64,
    pub backup_last_at: i64,
    pub backup_count: i64,
    pub backup_enabled: bool,
    pub backup_interval_hours: i64,
    pub update: Option<PanelUpdateStatus>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PanelUpdateStatus {
    pub current: String,
    pub latest: String,
    pub notes: String,
    pub checked_at: i64,
    pub available: bool,
    pub check_enabled: bool,
    pub error: String,
    /// One of `systemd`, `container`, `manual`.
    pub method: String,
    pub runtime: String,
    pub unit: String,
    pub binary: String,
    pub reason: String,
    pub can_update: bool,
    pub addon_updates: i64,
    pub node_latest: String,
    pub node_notes: String,
    pub node_error: String,
    pub nodes_behind: i64,
    #[serde(deserialize_with = "null_default")]
    pub node_cache: Vec<PanelUpdateStatusNodeCache>,
    pub node_cache_current: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PanelUpdateJob {
    pub id: String,
    pub from: String,
    pub to: String,
    /// One of `backup`, `download`, `verify`, `swap`, `restarting`, `done`, `error`, `rolled_back`.
    pub phase: String,
    pub message: String,
    pub error: String,
    pub backup: String,
    pub previous: String,
    pub actor: String,
    pub started_at: i64,
    pub finished_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PanelUpdate {
    pub status: Option<PanelUpdateStatus>,
    pub job: Option<PanelUpdateJob>,
    #[serde(deserialize_with = "null_default")]
    pub log: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SubThemeAuthor {
    pub name: String,
    pub github: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PanelUpdateStatusNodeCache {
    pub arch: String,
    pub version: String,
    pub current: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct McpReachability {
    pub url: String,
    pub host: String,
    pub https: bool,
    pub port443: bool,
    #[serde(deserialize_with = "null_default")]
    pub public_ipv4: Vec<String>,
    pub trusted_cert: Option<bool>,
    pub cert_error: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RefreshIncyKeyResult {
    pub key: String,
    pub fingerprint: String,
    pub scheme: String,
    pub version: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RefreshV2raytunKeyResult {
    pub key: String,
    pub fingerprint: String,
    pub scheme: String,
    pub bits: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SubThemes {
    pub dir: String,
    pub catalog_default: String,
    #[serde(deserialize_with = "null_default")]
    pub themes: Vec<SubTheme>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SubTheme {
    pub name: String,
    pub title: String,
    pub entry: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RefreshNodeCacheResult {
    pub status: Option<PanelUpdateStatus>,
    #[serde(deserialize_with = "null_default")]
    pub cached: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub kept: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub failed: Vec<RefreshNodeCacheResultFailed>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RefreshNodeCacheResultFailed {
    pub arch: String,
    pub reason: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RestartPanelResult {
    /// Always `restarting`.
    pub status: String,
    pub current: PanelAddress,
    pub next: PanelAddress,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GenerateEchKeypairResult {
    pub key: Secret,
    pub config: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PreviewLinkNamesResult {
    #[serde(deserialize_with = "null_default")]
    pub samples: Vec<PreviewLinkNamesResultSample>,
    pub problem: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PreviewLinkNamesResultSample {
    /// One of `direct`, `front`, `endpoint`.
    pub kind: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RealityKeypair {
    pub private_key: Secret,
    pub public_key: String,
    #[serde(deserialize_with = "null_default")]
    pub short_ids: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GenerateVlessEncryptionRequest {
    /// One of `x25519`, `mlkem768`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authentication: Option<String>,
    /// One of `native`, `xorpub`, `random`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seconds: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decryption: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GenerateVlessEncryptionResult {
    pub decryption: String,
    pub encryption: String,
    /// One of `x25519`, `mlkem768`.
    pub authentication: String,
}

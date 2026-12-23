use super::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Node {
    pub id: i64,
    pub licensed: bool,
    pub name: String,
    pub address: String,
    pub port: i64,
    /// One of `connecting`, `connected`, `error`, `disabled`.
    pub status: String,
    pub message: String,
    pub warnings: Option<Vec<String>>,
    pub remark: String,
    pub link_address: String,
    pub reality_sni: String,
    pub reality_handshake: String,
    pub reality_port: i64,
    pub xray_masks: Option<Extra>,
    pub is_local: bool,
    pub core_version: String,
    pub template_id: Option<i64>,
    pub multiplier: f64,
    pub enabled: bool,
    pub limit_bytes: i64,
    /// One of empty, `weekly`, `monthly`, `yearly`.
    pub limit_period: String,
    pub limit_start_day: i64,
    pub limit_start_month: i64,
    pub limit_disabled: bool,
    pub period_used: i64,
    pub period_start: i64,
    pub online: Option<i64>,
    pub live: Option<NodeLive>,
    /// One of empty, `node`, `panel`.
    pub fallback_cert_mode: String,
    pub fallback_cert_id: Option<i64>,
    pub up: i64,
    pub down: i64,
    pub ssh_host: String,
    pub ssh_port: i64,
    pub ssh_user: String,
    pub ssh_key_id: Option<i64>,
    pub ssh_key_installed: bool,
    pub setup: String,
    pub arch: String,
    pub node_version: String,
    pub needs_migration: bool,
    pub info_seen_at: i64,
    pub last_status_change: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Writable half of [`Node`].
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub xray_masks: Option<Extra>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_local: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiplier: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit_bytes: Option<i64>,
    /// One of empty, `weekly`, `monthly`, `yearly`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit_period: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit_start_day: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit_start_month: Option<i64>,
    /// One of empty, `node`, `panel`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_cert_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_cert_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_host: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_port: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_user: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_key_id: Option<i64>,
}

impl From<Node> for NodeInput {
    fn from(value: Node) -> Self {
        Self {
            name: Some(value.name),
            address: Some(value.address),
            port: Some(value.port),
            remark: Some(value.remark),
            link_address: Some(value.link_address),
            xray_masks: value.xray_masks,
            is_local: Some(value.is_local),
            template_id: value.template_id,
            multiplier: Some(value.multiplier),
            limit_bytes: Some(value.limit_bytes),
            limit_period: Some(value.limit_period),
            limit_start_day: Some(value.limit_start_day),
            limit_start_month: Some(value.limit_start_month),
            fallback_cert_mode: Some(value.fallback_cert_mode),
            fallback_cert_id: value.fallback_cert_id,
            ssh_host: Some(value.ssh_host),
            ssh_port: Some(value.ssh_port),
            ssh_user: Some(value.ssh_user),
            ssh_key_id: value.ssh_key_id,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SshCredentials {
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
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallRequest {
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
    /// One of `auto`, `script`, `docker`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// One of `upload`, `panel`, `github`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listen: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub panel_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insecure: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub install_key: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remember_host: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uninstall: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ProbeResult {
    pub fingerprint: String,
    pub host_key_new: bool,
    pub os_id: String,
    pub os_name: String,
    pub kernel: String,
    pub machine: String,
    pub arch: String,
    pub root: bool,
    pub systemd: bool,
    pub docker: bool,
    pub docker_version: String,
    pub compose: bool,
    pub curl: bool,
    pub tar: bool,
    pub pkg_manager: String,
    /// One of `none`, `script`, `docker`.
    pub installed: String,
    pub installed_version: String,
    pub service_state: String,
    pub container_state: String,
    pub image: String,
    pub listen: String,
    pub cert_present: bool,
    pub cached_setup: String,
    pub cached_arch: String,
    pub cached_version: String,
    pub cached_seen_at: i64,
    /// One of empty, `arch`, `method`, `missing`.
    pub mismatch: String,
    /// One of empty, `script`, `docker`.
    pub method: String,
    /// One of empty, `upload`, `panel`, `github`, `docker`.
    pub source: String,
    pub target_version: String,
    pub staged_version: String,
    pub latest_version: String,
    pub staged_for_arch: bool,
    pub key_installed: bool,
    #[serde(deserialize_with = "null_default")]
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct InstallJob {
    pub id: String,
    pub node_id: i64,
    /// One of `running`, `done`, `error`.
    pub status: String,
    pub message: String,
    pub method: String,
    pub version: String,
    pub started: i64,
    pub finished: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NodeUsage {
    pub start: i64,
    pub end: i64,
    #[serde(deserialize_with = "null_default")]
    pub users: Vec<NodeUserUsage>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NodeHealth {
    pub from: i64,
    pub to: i64,
    pub bucket: i64,
    pub recording: bool,
    #[serde(deserialize_with = "null_default")]
    pub samples: Vec<NodeHealthSample>,
    #[serde(deserialize_with = "null_default")]
    pub uptime: Vec<NodeHealthUptime>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TopUsers {
    pub start: i64,
    pub end: i64,
    #[serde(deserialize_with = "null_default")]
    pub users: Vec<TopUser>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NodeTotals {
    pub start: i64,
    pub end: i64,
    #[serde(deserialize_with = "null_default")]
    pub nodes: Vec<NodeUsageRow>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NodeLive {
    pub connections: i64,
    pub restarts: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error_at: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rejected: Option<BTreeMap<String, i64>>,
    pub seen_at: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<NodeLiveHost>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NodeTailnets {
    #[serde(deserialize_with = "null_default")]
    pub tailnets: Vec<NodeTailnet>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NodeTailnet {
    pub tag: String,
    pub state: String,
    pub host_name: String,
    #[serde(deserialize_with = "null_default")]
    pub addresses: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub endpoints: Vec<String>,
    pub public_endpoint: bool,
    #[serde(deserialize_with = "null_default")]
    pub peers: Vec<NodeTailnetPeer>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NodeTailnetPeer {
    pub host_name: String,
    #[serde(deserialize_with = "null_default")]
    pub addresses: Vec<String>,
    pub online: bool,
    pub direct: String,
    pub relay: String,
    pub last_handshake: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NodeConnections {
    pub total: i64,
    #[serde(deserialize_with = "null_default")]
    pub inbounds: BTreeMap<String, i64>,
    #[serde(deserialize_with = "null_default")]
    pub users: Vec<NodeConnectionsRow>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CloseConnsResult {
    pub closed: i64,
    pub nodes: i64,
    pub unsupported: i64,
    pub failed: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RouteTestForm {
    #[serde(deserialize_with = "null_default")]
    pub inbounds: Vec<RouteTestFormInbound>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct RouteTestRequest {
    pub inbound: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    /// One of `tcp`, `udp`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub address: String,
    pub port: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RouteTestStep {
    pub index: i64,
    pub rule: String,
    pub action: String,
    pub matched: bool,
    pub r#final: bool,
    /// One of `sniff`, `resolve`.
    pub skipped: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RouteDialResult {
    pub ok: bool,
    pub connect_ms: i64,
    pub answered: bool,
    pub unconfirmed: bool,
    pub error: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RealityOtherName {
    pub name: String,
    pub covered: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RealitySourceInfo {
    /// One of `he`, `scan`.
    pub source: String,
    pub prefix: String,
    pub names: i64,
    pub requests: i64,
    pub truncated: bool,
    pub error: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RealitySite {
    pub id: i64,
    pub node_id: i64,
    pub name: String,
    pub domain: String,
    #[serde(deserialize_with = "null_default")]
    pub others: Vec<RealityOtherName>,
    pub ip: String,
    /// One of `he`, `scan`, `custom`.
    pub source: String,
    pub neighbour: bool,
    pub listed: bool,
    pub host_pool: bool,
    pub ok: bool,
    /// One of empty, `name`, `resolve`, `connect`, `handshake`, `alpn`, `certificate`, `deadline`.
    pub step: String,
    pub error: String,
    pub tls: String,
    pub alpn: String,
    pub issuer: String,
    pub connect_ms: i64,
    pub checked_at: i64,
    pub test_result: Value,
    pub tested_at: i64,
    pub created_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RealityScan {
    #[serde(deserialize_with = "null_default")]
    pub addresses: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub prefixes: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub sources: Vec<RealitySourceInfo>,
    pub truncated: bool,
    pub scanned_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RealityCheck {
    #[serde(deserialize_with = "null_default")]
    pub addresses: Vec<String>,
    pub public_sources: bool,
    pub scan: Option<RealityScan>,
    #[serde(deserialize_with = "null_default")]
    pub sites: Vec<RealitySite>,
    pub run: Option<RealityRun>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RealityTarget {
    pub reality_sni: String,
    pub reality_handshake: String,
    pub reality_port: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RealityCell {
    /// One of `pending`, `running`, `ok`, `fail`.
    pub state: String,
    pub delay_ms: i64,
    pub step: String,
    pub error: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RealityRun {
    pub id: String,
    pub running: bool,
    pub port: i64,
    #[serde(deserialize_with = "null_default")]
    pub sources: Vec<RealityRunSource>,
    #[serde(deserialize_with = "null_default")]
    pub sites: Vec<i64>,
    #[serde(deserialize_with = "null_default")]
    pub cells: BTreeMap<String, BTreeMap<String, RealityCell>>,
    pub started_at: i64,
    pub finished_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RouteTestResult {
    #[serde(deserialize_with = "null_default")]
    pub steps: Vec<RouteTestStep>,
    pub action: String,
    pub rule_index: i64,
    pub rule: String,
    pub outbound: String,
    pub outbound_type: String,
    pub destination: String,
    pub error: String,
    pub dial: Option<RouteDialResult>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct RuleSetTestRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    pub address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RuleSetTestResult {
    #[serde(deserialize_with = "null_default")]
    pub results: Vec<RuleSetMatch>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CheckOutboundRow {
    pub tag: String,
    pub r#type: String,
    /// One of `outbound`, `endpoint`.
    pub kind: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OutboundCheckResult {
    pub ok: bool,
    pub delay: i64,
    pub error: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerInfo {
    pub core_version: String,
    pub node_version: String,
    pub uptime: i64,
    pub num_goroutine: i64,
    pub arch: String,
    pub setup: String,
    pub num_cpu: i64,
    pub mem_alloc: i64,
    pub mem_sys: i64,
    pub sys_mem_total: i64,
    pub sys_mem_used: i64,
    pub load_avg_1: f64,
    pub load_avg_5: f64,
    pub load_avg_15: f64,
    pub sys_swap_total: i64,
    pub sys_swap_used: i64,
    pub disk_total: i64,
    pub disk_used: i64,
    pub host_uptime: i64,
    pub cpu_busy: i64,
    pub cpu_total: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NodeUserUsage {
    pub user_id: i64,
    pub name: String,
    pub up: i64,
    pub down: i64,
    pub last: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NodeHealthSample {
    pub t: i64,
    pub disk_total: i64,
    pub disk_used: i64,
    pub mem_total: i64,
    pub mem_used: i64,
    pub load1: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NodeHealthUptime {
    pub from: i64,
    pub to: i64,
    /// One of `up`, `down`, `unknown`.
    pub state: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TopUser {
    pub user_id: i64,
    pub name: String,
    pub up: i64,
    pub down: i64,
    pub nodes: i64,
    pub last: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NodeLiveHost {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_total: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_used: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mem_total: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mem_used: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub load1: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampled_at: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NodeConnectionsRow {
    pub name: String,
    pub inbound: String,
    pub connections: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RouteTestFormInbound {
    pub tag: String,
    pub r#type: String,
    pub remark: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RealityRunSource {
    pub id: i64,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RuleSetMatch {
    pub tag: String,
    pub loaded: bool,
    pub matched: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRealitySitesRequest {
    pub ids: Vec<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_pool: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRealitySiteRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_pool: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct TestRealitySitesRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sites: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SetRealityTargetRequest {
    pub sni: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handshake: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeleteNodeResult {
    pub status: String,
    pub stopped: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveNodeRequest {
    pub address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_host: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_port: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_user: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RevokeNodeSshKeyResult {
    pub status: String,
    pub key_kept: bool,
    pub reason: String,
    pub kept_for: Option<RevokeNodeSshKeyResultKeptFor>,
    #[serde(deserialize_with = "null_default")]
    pub log: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RevokeNodeSshKeyResultKeptFor {
    /// One of `node`, `addon`.
    pub kind: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NodeInstallVersions {
    pub panel_version: String,
    pub default_image: String,
    #[serde(deserialize_with = "null_default")]
    pub arches: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub staged: Vec<NodeInstallVersionsStaged>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NodeInstallVersionsStaged {
    pub arch: String,
    pub version: String,
    pub size: i64,
    pub mod_time: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NodeInstallJobLog {
    pub job: Option<InstallJob>,
    #[serde(deserialize_with = "null_default")]
    pub lines: Vec<String>,
    pub cursor: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NodeLogs {
    #[serde(deserialize_with = "null_default")]
    pub lines: Vec<String>,
    pub cursor: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CloseNodeConnectionsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<String>,
    pub user: String,
}

use super::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TunnelOriginAddresses {
    pub origin_id: i64,
    #[serde(deserialize_with = "null_default")]
    pub hosts: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TunnelEffectiveHosts {
    pub origin_id: i64,
    #[serde(deserialize_with = "null_default")]
    pub hosts: Vec<String>,
    /// One of `tunnel`, `node`, `link`.
    pub source: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TunnelNodeHosts {
    pub node_id: i64,
    #[serde(deserialize_with = "null_default")]
    pub hosts: Vec<String>,
    pub updated_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Tunnel {
    pub id: i64,
    pub name: String,
    pub tag: String,
    /// One of `reverse`, `direct`.
    pub mode: String,
    pub relay_node_id: i64,
    pub relay_name: String,
    #[serde(deserialize_with = "null_default")]
    pub origin_ids: Vec<i64>,
    #[serde(deserialize_with = "null_default")]
    pub origin_names: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub addresses: Vec<TunnelOriginAddresses>,
    #[serde(deserialize_with = "null_default")]
    pub effective_hosts: Vec<TunnelEffectiveHosts>,
    #[serde(deserialize_with = "null_default")]
    pub profiles: Vec<TunnelProfile>,
    /// One of `balance`, `priority`.
    pub balance: String,
    pub workers: i64,
    pub stream_window: i64,
    pub enabled: bool,
    pub owns_relay_final: bool,
    /// One of `disabled`, `noOrigin`, `shared`, `steered`.
    pub final_reason: String,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Writable half of [`Tunnel`].
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TunnelInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// One of `reverse`, `direct`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relay_node_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin_ids: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addresses: Option<Vec<TunnelOriginAddresses>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profiles: Option<Vec<TunnelProfile>>,
    /// One of `balance`, `priority`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workers: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_window: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

impl From<Tunnel> for TunnelInput {
    fn from(value: Tunnel) -> Self {
        Self {
            name: Some(value.name),
            mode: Some(value.mode),
            relay_node_id: Some(value.relay_node_id),
            origin_ids: Some(value.origin_ids),
            addresses: Some(value.addresses),
            profiles: Some(value.profiles),
            balance: Some(value.balance),
            workers: Some(value.workers),
            stream_window: Some(value.stream_window),
            enabled: Some(value.enabled),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TunnelReset {
    pub tag: String,
    #[serde(deserialize_with = "null_default")]
    pub nodes: Vec<TunnelResetNode>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TunnelBulkResult {
    pub op: String,
    pub matched: i64,
    pub affected: i64,
    pub failed: i64,
    pub error: String,
    #[serde(deserialize_with = "null_default")]
    pub problems: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TunnelProfile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listen_port: Option<i64>,
    pub tls: Value,
    pub transport: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workers: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TunnelStatus {
    pub tag: String,
    pub healthy: bool,
    pub sessions: i64,
    pub relay: Option<TunnelHalfStatus>,
    #[serde(deserialize_with = "null_default")]
    pub origins: Vec<TunnelHalfStatus>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TunnelHalfStatus {
    pub node_id: i64,
    pub node_name: String,
    pub reachable: bool,
    pub error: String,
    #[serde(deserialize_with = "null_default")]
    pub sessions: Vec<TunnelHalfStatusSession>,
    #[serde(deserialize_with = "null_default")]
    pub peers: Vec<TunnelHalfStatusPeer>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TunnelResetNode {
    pub node_id: i64,
    pub node_name: String,
    pub relay: bool,
    pub ok: bool,
    pub error: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TunnelHalfStatusSession {
    pub name: String,
    pub origin_id: i64,
    pub streams: i64,
    pub uptime: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TunnelHalfStatusPeer {
    pub name: String,
    pub origin_id: i64,
    pub server: String,
    pub live: i64,
    pub want: i64,
    pub backoff: String,
    pub last_error: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ResetTunnelNodeHostsResult {
    pub status: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateTunnelRequest {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relay_node_id: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkTunnelsRequest {
    /// One of `enable`, `disable`, `delete`, `edit`.
    pub op: String,
    pub ids: Vec<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin_ids: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workers: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_window: Option<i64>,
    /// One of `balance`, `priority`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance: Option<String>,
}

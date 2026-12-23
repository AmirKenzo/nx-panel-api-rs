use super::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PathTelemetryPage {
    pub active: bool,
    pub cursor: i64,
    pub gap: bool,
    #[serde(deserialize_with = "null_default")]
    pub samples: Vec<PathSample>,
    #[serde(deserialize_with = "null_default")]
    pub tunnels: Vec<TunnelSample>,
    #[serde(deserialize_with = "null_default")]
    pub nodes: Vec<PathTelemetryNode>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TunnelSample {
    pub cursor: i64,
    pub node_id: i64,
    pub date_time: i64,
    pub tunnel: String,
    pub peer: String,
    pub server: String,
    /// One of `dial`, `accept`.
    pub side: String,
    pub attempts: i64,
    pub up: i64,
    #[serde(deserialize_with = "null_default")]
    pub failed: BTreeMap<String, i64>,
    pub flapped: i64,
    pub lifetime_p50: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContributorKey {
    pub fingerprint: String,
    pub at: i64,
    /// One of `heartbeat`, `check-in`.
    pub channel: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PathSample {
    pub cursor: i64,
    pub node_id: i64,
    pub date_time: i64,
    pub inbound: String,
    /// One of `tcp`, `udp`.
    pub network: String,
    pub prefix: String,
    /// One of `peer`, `trusted-header`, `xff-any`.
    pub source_kind: String,
    pub accepted: i64,
    #[serde(deserialize_with = "null_default")]
    pub failed: BTreeMap<String, i64>,
    #[serde(deserialize_with = "null_default")]
    pub failed_sig: BTreeMap<String, i64>,
    pub authed: i64,
    pub early_close: i64,
    pub refused: i64,
    pub replayed: i64,
    pub follow_up_fail: i64,
    pub dur_p50: i64,
    pub rtt_p50: i64,
    pub retrans_ppm: i64,
    pub up: i64,
    pub down: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct OrderHints {
    /// Always `1`.
    pub v: i64,
    pub expires_at: i64,
    pub groups: Vec<OrderHintGroup>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PathTelemetryNode {
    pub id: i64,
    pub name: String,
    /// One of `on`, `off`, `unsupported`, `unknown`.
    pub state: String,
    #[serde(deserialize_with = "null_default")]
    pub inbounds: Vec<PathTelemetryNodeInbound>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PathTelemetryNodeInbound {
    pub tag: String,
    /// One of `inbound`, `endpoint`.
    pub kind: String,
    pub r#type: String,
    pub transport: String,
    /// One of `none`, `tls`, `reality`.
    pub security: String,
    pub fronted: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct OrderHintGroup {
    pub cidrs: Vec<String>,
    pub order: OrderHintOrder,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct OrderHintOrder {
    pub nodes: Vec<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbounds: Option<BTreeMap<String, Vec<String>>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderHintsStored {
    pub groups: i64,
    pub expires_at: i64,
}

use super::*;

/// Dense traffic series: point `i` starts at `start_time + i * bucket_span`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct StatsSeries {
    /// `false` when the panel keeps no traffic history, so every series is empty.
    pub recording: bool,
    pub start_time: i64,
    pub end_time: i64,
    /// Seconds per point.
    pub bucket_span: i64,
    #[serde(deserialize_with = "null_default")]
    pub up: Vec<i64>,
    #[serde(deserialize_with = "null_default")]
    pub down: Vec<i64>,
    pub total_up: i64,
    pub total_down: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserNodeUsage {
    pub start: i64,
    pub end: i64,
    #[serde(deserialize_with = "null_default")]
    pub nodes: Vec<NodeUsageRow>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NodeUsageRow {
    pub node_id: i64,
    /// Empty for a node deleted since.
    pub name: String,
    pub up: i64,
    pub down: i64,
    pub last: i64,
}

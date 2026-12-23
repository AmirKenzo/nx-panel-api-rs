use super::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigFilter {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbounds: Option<Vec<ConfigRule>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoints: Option<Vec<ConfigRule>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigFilterPreviewRow {
    pub id: i64,
    pub tag: String,
    pub r#type: String,
    pub security: String,
    pub transport: String,
    pub allowed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigRule {
    /// One of `protocol`, `tag`, `security`, `transport`.
    pub field: String,
    /// One of `eq`, `neq`, `in`, `notIn`, `prefix`, `suffix`, `contains`.
    pub op: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserConnections {
    #[serde(deserialize_with = "null_default")]
    pub connections: Vec<UserConnection>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SessionInfo {
    pub id: String,
    pub inbound: String,
    pub user: String,
    pub outbound: String,
    /// One of `tcp`, `udp`.
    pub network: String,
    pub source: String,
    pub destination: String,
    pub rule: String,
    pub created_at: i64,
    pub up: i64,
    pub down: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UserSessions {
    pub node_id: i64,
    pub node: String,
    pub total: i64,
    #[serde(deserialize_with = "null_default")]
    pub inbounds: BTreeMap<String, i64>,
    #[serde(deserialize_with = "null_default")]
    pub outbounds: BTreeMap<String, i64>,
    #[serde(deserialize_with = "null_default")]
    pub sessions: Vec<SessionInfo>,
    pub truncated: bool,
    pub supported: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CloseConnsFilter {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserAddresses {
    pub limit: i64,
    #[serde(deserialize_with = "null_default")]
    pub addresses: Vec<UserAddress>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UserConnection {
    pub node_id: i64,
    pub node: String,
    pub inbound: String,
    pub connections: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UserAddress {
    pub address: String,
    pub seen_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigFilterOptions {
    #[serde(deserialize_with = "null_default")]
    pub inbounds: BTreeMap<String, Vec<String>>,
    #[serde(deserialize_with = "null_default")]
    pub endpoints: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewConfigFilterRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all_templates: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_ids: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admin_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_filter: Option<ConfigFilter>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PreviewConfigFilterResult {
    #[serde(deserialize_with = "null_default")]
    pub inbounds: Vec<ConfigFilterPreviewRow>,
    #[serde(deserialize_with = "null_default")]
    pub endpoints: Vec<ConfigFilterPreviewRow>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UserOwner {
    pub id: i64,
    pub username: String,
    /// One of `admin`, `resale`.
    pub base: String,
    pub users: i64,
    pub templates_only: bool,
    #[serde(deserialize_with = "null_default")]
    pub template_ids: Vec<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserAppConfigs {
    #[serde(deserialize_with = "null_default")]
    pub configs: Vec<UserAppConfig>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UserAppConfig {
    pub name: String,
    /// One of `openvpn`, `openconnect`, `wireguard`, `ikev2-apple`, `ikev2-android`, `ikev2-windows`, `sstp-windows`.
    pub r#type: String,
    pub file_name: String,
    pub content: String,
}

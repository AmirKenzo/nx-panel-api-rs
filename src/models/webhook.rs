use super::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EventInfo {
    pub name: String,
    /// One of `user`, `node`, `admin`, `panel`.
    pub family: String,
    pub scope: String,
    pub description: String,
    #[serde(deserialize_with = "null_default")]
    pub payload: Vec<EventInfoPayload>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebhookInput {
    pub name: String,
    pub url: String,
    /// One of `manual`, `addon`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admin_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret: Option<Secret>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Webhook {
    pub id: i64,
    /// One of `manual`, `addon`.
    pub kind: String,
    pub name: String,
    pub url: String,
    #[serde(deserialize_with = "null_default")]
    pub events: Vec<String>,
    pub admin_id: i64,
    pub token_id: i64,
    pub enabled: bool,
    pub signed: bool,
    pub failures: i64,
    pub failing_since: i64,
    pub disabled_at: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub secret: Secret,
    pub managed_by: Option<AddonRef>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct EventDelivery {
    pub id: i64,
    pub outbox_id: i64,
    pub event: String,
    /// One of `pending`, `delivered`, `dead`.
    pub status: String,
    pub attempt: i64,
    pub status_code: i64,
    pub error: String,
    pub created_at: i64,
    pub next_at: i64,
    pub delivered_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EventInfoPayload {
    pub name: String,
    pub r#type: String,
}

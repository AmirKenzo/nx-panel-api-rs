use super::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PanelService {
    pub key: String,
    pub enabled: bool,
    pub testable: bool,
    #[serde(deserialize_with = "null_default")]
    pub fields: Vec<PanelServiceField>,
    pub last_run_at: i64,
    pub last_ok_at: i64,
    pub last_error: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TelegramChat {
    pub id: i64,
    pub chat_id: i64,
    pub title: String,
    pub admin_id: i64,
    pub username: String,
    /// One of `en`, `fa`, `ru`, `zh`.
    pub lang: String,
    pub paired_at: i64,
    pub subscriber_id: i64,
    #[serde(deserialize_with = "null_default")]
    pub events: Vec<String>,
    pub enabled: bool,
    pub failures: i64,
    pub disabled_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TelegramPairing {
    pub code: String,
    pub admin_id: i64,
    pub lang: String,
    #[serde(deserialize_with = "null_default")]
    pub events: Vec<String>,
    pub expires_at: i64,
    pub link: String,
    pub group_link: String,
    /// One of `pending`, `pairing`, `paired`, `expired`.
    pub status: String,
    pub chat: Option<TelegramChat>,
    pub error: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SsoProvider {
    pub id: i64,
    pub kind: String,
    pub name: String,
    pub enabled: bool,
    pub sort_order: i64,
    #[serde(deserialize_with = "null_default")]
    pub fields: Vec<SsoProviderField>,
    pub last_run_at: i64,
    pub last_ok_at: i64,
    pub last_error: String,
    pub links: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SsoProviderInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config: Option<BTreeMap<String, String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SsoLink {
    pub id: i64,
    pub admin_id: i64,
    pub username: String,
    pub provider_id: i64,
    pub provider_kind: String,
    pub provider_name: String,
    pub issuer: String,
    pub label: String,
    pub created_at: i64,
    pub last_login_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct EmailRecipient {
    pub id: i64,
    pub address: String,
    pub admin_id: i64,
    pub username: String,
    /// One of `en`, `fa`, `ru`, `zh`.
    pub lang: String,
    pub added_at: i64,
    pub subscriber_id: i64,
    #[serde(deserialize_with = "null_default")]
    pub events: Vec<String>,
    pub enabled: bool,
    pub failures: i64,
    pub disabled_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct EmailPending {
    pub id: String,
    pub admin_id: i64,
    pub address: String,
    pub lang: String,
    #[serde(deserialize_with = "null_default")]
    pub events: Vec<String>,
    pub expires_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct EmailRecipientInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// One of `en`, `fa`, `ru`, `zh`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct PanelServiceInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config: Option<BTreeMap<String, String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PanelServiceField {
    pub key: String,
    pub secret: bool,
    pub required: bool,
    pub set: bool,
    pub value: String,
    #[serde(deserialize_with = "null_default")]
    pub options: Vec<String>,
    pub multiline: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SsoProviderField {
    pub key: String,
    pub secret: bool,
    pub required: bool,
    pub set: bool,
    pub value: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServiceTestResult {
    pub ok: bool,
    pub error: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MyTelegram {
    pub available: bool,
    #[serde(deserialize_with = "null_default")]
    pub chats: Vec<TelegramChat>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NoticeEvent {
    pub name: String,
    /// One of `user`, `node`, `admin`, `panel`.
    pub family: String,
    pub title: String,
    pub allowed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct PairMyTelegramRequest {
    /// One of `en`, `fa`, `ru`, `zh`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct UpdateMyTelegramChatRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// One of `en`, `fa`, `ru`, `zh`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairTelegramRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admin_id: Option<i64>,
    /// One of `en`, `fa`, `ru`, `zh`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct UpdateTelegramChatRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// One of `en`, `fa`, `ru`, `zh`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateEmailRecipientRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admin_id: Option<i64>,
    pub address: String,
    /// One of `en`, `fa`, `ru`, `zh`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MyEmail {
    pub available: bool,
    #[serde(deserialize_with = "null_default")]
    pub recipients: Vec<EmailRecipient>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct CreateMyEmailRecipientRequest {
    pub address: String,
    /// One of `en`, `fa`, `ru`, `zh`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OidcPreset {
    pub kind: String,
    /// One of `oidc`, `oauth2`.
    pub protocol: String,
    #[serde(deserialize_with = "null_default")]
    pub fields: Vec<OidcPresetField>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OidcPresetField {
    pub key: String,
    pub secret: bool,
    pub required: bool,
    pub default: String,
}

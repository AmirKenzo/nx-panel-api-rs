use super::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SubscriptionInfo {
    pub user: Option<SubscriptionInfoUser>,
    pub usage: Option<SubscriptionInfoUsage>,
    pub expire: Option<SubscriptionInfoExpire>,
    pub reset: Option<SubscriptionInfoReset>,
    #[serde(deserialize_with = "null_default")]
    pub configs: Vec<SubscriptionInfoConfig>,
    #[serde(deserialize_with = "null_default")]
    pub apps: Vec<SubscriptionInfoApp>,
    #[serde(deserialize_with = "null_default")]
    pub app_groups: Vec<SubscriptionInfoAppGroup>,
    /// One of `ios`, `android`, `windows`, `macos`, `linux`, empty.
    pub platform: String,
    pub sub: Option<SubscriptionInfoSub>,
    pub panel: Option<SubscriptionInfoPanel>,
    pub asset_base: String,
    pub lang: String,
    /// One of `ltr`, `rtl`.
    pub dir: String,
    pub now: i64,
    pub timezone: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SubscriptionInfoUser {
    pub name: String,
    pub remark: String,
    pub desc: String,
    pub group: String,
    pub sub_id: String,
    pub enable: bool,
    pub online: bool,
    pub online_at: i64,
    /// One of `active`, `disabled`, `pending`, `expired`, `limited`.
    pub status: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SubscriptionInfoUsage {
    pub up: i64,
    pub down: i64,
    pub used: i64,
    pub total: i64,
    pub remaining: i64,
    pub percent: i64,
    pub unlimited: bool,
    pub used_text: String,
    pub total_text: String,
    pub remaining_text: String,
    pub total_up: i64,
    pub total_down: i64,
    pub lifetime: i64,
    pub lifetime_text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SubscriptionInfoExpire {
    pub at: i64,
    pub never: bool,
    pub expired: bool,
    pub days: i64,
    pub pending: bool,
    pub duration: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SubscriptionInfoReset {
    pub auto: bool,
    pub days: i64,
    pub next: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SubscriptionInfoConfig {
    pub name: String,
    pub protocol: String,
    pub server: String,
    pub port: i64,
    pub address: String,
    pub network: String,
    pub security: String,
    pub link: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SubscriptionInfoApp {
    pub name: String,
    pub r#type: String,
    pub file_name: String,
    pub content: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SubscriptionInfoAppGroup {
    pub protocol: String,
    pub title: String,
    pub qr: bool,
    #[serde(deserialize_with = "null_default")]
    pub apps: Vec<SubscriptionInfoAppGroupApp>,
    #[serde(deserialize_with = "null_default")]
    pub platforms: Vec<SubscriptionInfoAppGroupPlatform>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SubscriptionInfoAppGroupApp {
    pub name: String,
    pub r#type: String,
    pub file_name: String,
    pub content: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SubscriptionInfoAppGroupPlatform {
    /// One of `ios`, `android`, `windows`, `macos`.
    pub id: String,
    pub label: String,
    pub default: bool,
    #[serde(deserialize_with = "null_default")]
    pub apps: Vec<SubscriptionInfoAppGroupPlatformApp>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SubscriptionInfoAppGroupPlatformApp {
    pub name: String,
    pub r#type: String,
    pub file_name: String,
    pub content: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SubscriptionInfoSub {
    pub url: String,
    #[serde(deserialize_with = "null_default")]
    pub urls: BTreeMap<String, String>,
    pub update_interval: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SubscriptionInfoPanel {
    pub title: String,
    pub support_url: String,
    pub announce: String,
    pub theme: String,
    pub version: String,
}

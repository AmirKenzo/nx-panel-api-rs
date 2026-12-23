use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::json;

use super::*;

const ONLINE_WINDOW_SECS: i64 = 90;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UserStatus {
    Active,
    Disabled,
    /// The plan starts with the first connection, which has not happened.
    Pending,
    Expired,
    Limited,
}

impl UserStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Disabled => "disabled",
            Self::Pending => "pending",
            Self::Expired => "expired",
            Self::Limited => "limited",
        }
    }
}

impl std::fmt::Display for UserStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UserSort {
    Id,
    Name,
    Usage,
    Remaining,
    Expiry,
    OnlineAt,
    SubFetchedAt,
    SubSeenAt,
    CreatedAt,
    UpdatedAt,
}

impl UserSort {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::Name => "name",
            Self::Usage => "usage",
            Self::Remaining => "remaining",
            Self::Expiry => "expiry",
            Self::OnlineAt => "online_at",
            Self::SubFetchedAt => "sub_fetched_at",
            Self::SubSeenAt => "sub_seen_at",
            Self::CreatedAt => "created_at",
            Self::UpdatedAt => "updated_at",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortOrder {
    Asc,
    Desc,
}

impl SortOrder {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
        }
    }
}

/// Calendar of a reset cycle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Calendar {
    #[default]
    #[serde(rename = "")]
    Gregorian,
    #[serde(rename = "jalali")]
    Jalali,
}

/// Times are unix seconds, traffic is bytes, and `0` means unlimited or never.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct User {
    pub id: i64,
    pub name: String,
    pub enable: bool,
    /// `manual`, `expiry`, `volume`, `resale-volume`, `resale-expiry` or empty.
    pub disabled_reason: String,
    /// The account's credentials.
    pub config: Value,
    pub desc: String,
    #[serde(deserialize_with = "null_default")]
    pub contact: BTreeMap<String, String>,
    pub sub_token: String,
    pub sub_id: String,
    /// Absolute subscription link.
    pub sub_url: String,
    pub remark: String,
    pub group: String,
    pub admin_id: i64,
    pub owner_name: String,
    pub volume: i64,
    pub speed_limit: i64,
    pub ip_limit: i64,
    pub device_limit: i64,
    /// Provisional while the plan waits for its first connection.
    pub expiry: i64,
    pub duration: i64,
    pub activated_at: i64,
    pub up: i64,
    pub down: i64,
    pub total_up: i64,
    pub total_down: i64,
    pub online_at: i64,
    pub sub_fetched_at: i64,
    pub sub_seen_at: i64,
    pub sub_client: String,
    pub auto_reset: bool,
    pub reset_days: i64,
    /// Empty for the rolling cycle of `reset_days`, else `weekly`, `monthly` or `yearly`.
    pub reset_period: String,
    pub reset_start_day: i64,
    pub reset_start_month: i64,
    pub reset_calendar: String,
    pub next_reset: i64,
    pub all_templates: bool,
    pub owner_templates: bool,
    #[serde(deserialize_with = "null_default")]
    pub template_ids: Vec<i64>,
    pub config_filter: Option<ConfigFilter>,
    /// `false` for a row past the licence cap: it is served nowhere and refuses edits.
    pub licensed: Option<bool>,
    pub created_at: i64,
    /// Also the `version` a [`UserPatch`] can be guarded with.
    pub updated_at: i64,
    #[serde(flatten)]
    pub extra: Extra,
}

impl User {
    /// Traffic used in the current cycle.
    pub fn used_traffic(&self) -> i64 {
        self.up.saturating_add(self.down)
    }

    /// Bytes left, or `None` for unlimited traffic.
    pub fn remaining_traffic(&self) -> Option<i64> {
        (self.volume > 0).then(|| (self.volume - self.used_traffic()).max(0))
    }

    pub fn is_pending(&self) -> bool {
        self.duration > 0 && self.activated_at == 0
    }

    pub fn status(&self) -> UserStatus {
        self.status_at(unix_now())
    }

    /// The status at a unix time. An account the panel itself switched off for its date or
    /// its traffic counts as expired or limited, not as disabled.
    pub fn status_at(&self, now: i64) -> UserStatus {
        if !self.enable {
            return match self.disabled_reason.as_str() {
                "expiry" => UserStatus::Expired,
                "volume" => UserStatus::Limited,
                _ => UserStatus::Disabled,
            };
        }
        if self.is_pending() {
            UserStatus::Pending
        } else if self.expiry > 0 && self.expiry <= now {
            UserStatus::Expired
        } else if self.volume > 0 && self.used_traffic() >= self.volume {
            UserStatus::Limited
        } else {
            UserStatus::Active
        }
    }

    pub fn is_online(&self) -> bool {
        self.online_at > 0 && unix_now() - self.online_at <= ONLINE_WINDOW_SECS
    }
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}

macro_rules! request_body {
    (
        $(#[$struct_meta:meta])*
        pub struct $name:ident($($required:ident: $required_ty:ty),*) {
            $($(#[$meta:meta])* $field:ident: $ty:ty,)*
        }
    ) => {
        $(#[$struct_meta])*
        #[derive(Clone, Debug, Default, PartialEq, Serialize)]
        #[serde(rename_all = "camelCase")]
        pub struct $name {
            $(pub $required: $required_ty,)*
            $(
                $(#[$meta])*
                #[serde(skip_serializing_if = "Option::is_none")]
                pub $field: Option<$ty>,
            )*
        }
    };
}

request_body! {
    /// Body of [`create_user`](crate::NxClient::create_user). Credentials left out of
    /// `config` are generated by the panel.
    /// Also the body of [`replace_user`](crate::NxClient::replace_user), built with
    /// `UserCreate::from(user)`.
    pub struct UserCreate(name: String) {
        enable: bool,
        config: Value,
        desc: String,
        contact: BTreeMap<String, String>,
        sub_id: String,
        remark: String,
        group: String,
        admin_id: i64,
        volume: i64,
        speed_limit: i64,
        ip_limit: i64,
        device_limit: i64,
        expiry: i64,
        /// Seconds from the first connection, instead of a fixed `expiry`.
        duration: i64,
        auto_reset: bool,
        /// Rolling cycle; read only while `reset_period` is empty.
        reset_days: i64,
        /// `weekly`, `monthly` or `yearly`.
        reset_period: String,
        reset_start_day: i64,
        reset_start_month: i64,
        reset_calendar: String,
        all_templates: bool,
        owner_templates: bool,
        template_ids: Vec<i64>,
        config_filter: ConfigFilter,
        /// Overwrites the limits in this body and wraps the name in the plan's prefix and suffix.
        plan_id: i64,
    }
}

impl UserCreate {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }

    /// Serves the user on these templates only.
    pub fn with_templates(mut self, ids: Vec<i64>) -> Self {
        self.all_templates = Some(false);
        self.template_ids = Some(ids);
        self
    }
}

request_body! {
    /// Body of [`patch_user`](crate::NxClient::patch_user): unset fields keep their value.
    pub struct UserPatch() {
        /// The `updated_at` last read; the edit is refused with 409 if the user changed since.
        version: i64,
        name: String,
        enable: bool,
        /// Credentials left out or empty keep their value, while `flow` left out is cleared. To
        /// revoke credentials, send new ones made by the caller.
        config: Value,
        desc: String,
        /// Replaced as a whole.
        contact: BTreeMap<String, String>,
        sub_id: String,
        remark: String,
        group: String,
        admin_id: i64,
        volume: i64,
        speed_limit: i64,
        ip_limit: i64,
        device_limit: i64,
        expiry: i64,
        duration: i64,
        auto_reset: bool,
        reset_days: i64,
        reset_period: String,
        reset_start_day: i64,
        reset_start_month: i64,
        reset_calendar: String,
        all_templates: bool,
        owner_templates: bool,
        template_ids: Vec<i64>,
        activated_at: i64,
        next_reset: i64,
        /// `Some(None)` lifts the filter.
        config_filter: Option<ConfigFilter>,
    }
}

impl UserPatch {
    /// Serves the user on these templates only.
    pub fn with_templates(mut self, ids: Vec<i64>) -> Self {
        self.all_templates = Some(false);
        self.template_ids = Some(ids);
        self
    }
}

request_body! {
    /// What a renewal adds. Time counts from the later of now and the current expiry.
    pub struct UserRenewal() {
        /// Not together with `months`.
        days: i64,
        months: i64,
        /// Read with `months` only.
        calendar: Calendar,
        /// Bytes added to the volume.
        traffic: i64,
        reset_usage: bool,
        /// Starts the period today: the days left are dropped and the usage starts over. Needs
        /// `days` or `months`, and takes `volume` instead of `traffic`.
        fresh: bool,
        /// With `fresh` only: the new volume in bytes, `0` for unlimited.
        volume: i64,
    }
}

impl From<User> for UserCreate {
    fn from(user: User) -> Self {
        Self {
            name: user.name,
            enable: Some(user.enable),
            config: Some(user.config),
            desc: Some(user.desc),
            contact: Some(user.contact),
            sub_id: Some(user.sub_id),
            remark: Some(user.remark),
            group: Some(user.group),
            admin_id: Some(user.admin_id),
            volume: Some(user.volume),
            speed_limit: Some(user.speed_limit),
            ip_limit: Some(user.ip_limit),
            device_limit: Some(user.device_limit),
            expiry: Some(user.expiry),
            duration: Some(user.duration),
            auto_reset: Some(user.auto_reset),
            reset_days: Some(user.reset_days),
            reset_period: Some(user.reset_period),
            reset_start_day: Some(user.reset_start_day),
            reset_start_month: Some(user.reset_start_month),
            reset_calendar: Some(user.reset_calendar),
            all_templates: Some(user.all_templates),
            owner_templates: Some(user.owner_templates),
            template_ids: Some(user.template_ids),
            config_filter: user.config_filter,
            plan_id: None,
        }
    }
}

request_body! {
    /// Limits [`BulkOp::Limits`] writes; unset ones keep their value.
    pub struct UserLimits() {
        volume: i64,
        expiry: i64,
        speed_limit: i64,
        ip_limit: i64,
        device_limit: i64,
        /// Switching it on needs `reset_days` or `reset_period` beside it.
        auto_reset: bool,
        reset_days: i64,
        reset_period: String,
        reset_start_day: i64,
        reset_start_month: i64,
        reset_calendar: String,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BulkOp {
    /// Leaves off, and counts as blocked, users past their date or volume.
    Enable,
    Disable,
    ResetTraffic,
    ResetDevices,
    Delete,
    /// `from_now` counts an expired user's time from today and needs a positive amount.
    AddDays {
        days: i64,
        from_now: bool,
    },
    AddMonths {
        months: i64,
        calendar: Calendar,
        from_now: bool,
    },
    AddTraffic {
        bytes: i64,
    },
    Limits(UserLimits),
    /// `0` hands the users to the panel.
    Owner {
        admin_id: i64,
    },
    AddTemplate {
        template_id: i64,
    },
    RemoveTemplate {
        template_id: i64,
    },
    /// `None` lifts the filter.
    ConfigFilter(Option<ConfigFilter>),
}

impl BulkOp {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Enable => "enable",
            Self::Disable => "disable",
            Self::ResetTraffic => "reset-traffic",
            Self::ResetDevices => "reset-devices",
            Self::Delete => "delete",
            Self::AddDays { .. } => "add-days",
            Self::AddMonths { .. } => "add-months",
            Self::AddTraffic { .. } => "add-traffic",
            Self::Limits(_) => "limits",
            Self::Owner { .. } => "owner",
            Self::AddTemplate { .. } => "add-template",
            Self::RemoveTemplate { .. } => "remove-template",
            Self::ConfigFilter(_) => "config-filter",
        }
    }

    pub(crate) fn body(&self) -> Value {
        match self {
            Self::AddDays { days, from_now } => json!({ "days": days, "fromNow": from_now }),
            Self::AddMonths {
                months,
                calendar,
                from_now,
            } => json!({ "months": months, "calendar": calendar, "fromNow": from_now }),
            Self::AddTraffic { bytes } => json!({ "bytes": bytes }),
            Self::Limits(limits) => json!(limits),
            Self::Owner { admin_id } => json!({ "adminId": admin_id }),
            Self::AddTemplate { template_id } | Self::RemoveTemplate { template_id } => {
                json!({ "templateId": template_id })
            }
            Self::ConfigFilter(filter) => json!({ "configFilter": filter }),
            _ => json!({}),
        }
    }
}

/// Body of [`generate_users`](crate::NxClient::generate_users).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct UsersGenerate {
    /// At most 500.
    pub count: i64,
    /// Name with a counter (`{n}`, `{nnn}`), a random part (`{r}`, `{r8}`) or both.
    pub pattern: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<i64>,
    /// What every account gets; its name is ignored.
    #[serde(flatten)]
    pub user: UserCreate,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneratedUsers {
    #[serde(deserialize_with = "null_default")]
    pub created: Vec<User>,
    /// Names already taken.
    #[serde(deserialize_with = "null_default")]
    pub skipped: Vec<String>,
    pub room: i64,
    /// Why the batch stopped part way.
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BulkResult {
    pub op: String,
    pub matched: i64,
    pub affected: i64,
    /// Rows the operation left alone on purpose.
    pub blocked: i64,
    /// Rows never reached after an error.
    pub failed: i64,
    /// Highest user id dealt with, when the run stopped early.
    pub applied_through: Option<i64>,
    /// Why the run stopped early.
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UsersSummary {
    pub total: i64,
    pub online: i64,
    pub active: i64,
    pub pending: i64,
    pub limited: i64,
    pub expired: i64,
    pub disabled: i64,
    pub never_fetched: i64,
    /// Rows past the licence cap.
    pub unlicensed: i64,
    #[serde(deserialize_with = "null_default")]
    pub groups: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserDevices {
    pub limit: i64,
    #[serde(deserialize_with = "null_default")]
    pub devices: Vec<UserDevice>,
}

/// Every text field is what the client app sent.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UserDevice {
    pub id: i64,
    pub user_id: i64,
    pub hwid: String,
    pub platform: String,
    pub os_version: String,
    pub model: String,
    pub user_agent: String,
    pub first_seen: i64,
    pub last_seen: i64,
}

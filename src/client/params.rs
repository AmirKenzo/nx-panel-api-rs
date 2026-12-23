use crate::models::{SortOrder, UserSort, UserStatus};
use crate::query::Query;

/// Paging and search every list route takes. The panel defaults to 100 rows, at most 1000.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListParams {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    /// Case-insensitive substring search.
    pub q: Option<String>,
    /// Only rows changed at or after this unix time.
    pub updated_since: Option<i64>,
}

impl ListParams {
    pub(super) fn query(&self) -> Query {
        Query::new()
            .opt("limit", self.limit)
            .opt("offset", self.offset)
            .opt("q", self.q.as_deref())
            .opt("updated_since", self.updated_since)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetUsersParams {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    /// Any of these; empty means every status.
    pub status: Vec<UserStatus>,
    pub never_expires: bool,
    /// Case-insensitive substring of the name, group, description, remark or subscription id.
    pub q: Option<String>,
    pub updated_since: Option<i64>,
    pub online: Option<bool>,
    pub group: Option<String>,
    /// Owner's admin id, `0` for the panel, or `me`.
    pub admin_id: Option<String>,
    pub template_id: Option<i64>,
    pub node_id: Option<i64>,
    pub inbound_id: Option<i64>,
    pub endpoint_id: Option<i64>,
    pub protocol: Option<String>,
    /// Leaves out users that never expire.
    pub expires_after: Option<i64>,
    /// Leaves out users that never expire.
    pub expires_before: Option<i64>,
    /// Whether the plan still waits for its first connection.
    pub pending: Option<bool>,
    pub used_min: Option<i64>,
    pub used_max: Option<i64>,
    pub auto_reset: Option<bool>,
    pub sub_fetched: Option<bool>,
    pub contact_telegram_id: Option<String>,
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub contact_bale_id: Option<String>,
    pub contact_soroush_id: Option<String>,
    pub contact_rubika_id: Option<String>,
    pub sort: Option<UserSort>,
    pub order: Option<SortOrder>,
}

impl GetUsersParams {
    pub(super) fn query(&self) -> Query {
        self.filter()
            .opt("limit", self.limit)
            .opt("offset", self.offset)
            .opt("sort", self.sort.map(|sort| sort.as_str()))
            .opt("order", self.order.map(|order| order.as_str()))
    }

    pub(super) fn filter(&self) -> Query {
        let status = self
            .status
            .iter()
            .map(UserStatus::as_str)
            .collect::<Vec<_>>()
            .join(",");
        Query::new()
            .opt("status", (!status.is_empty()).then_some(status))
            .opt("expiry", self.never_expires.then_some("never"))
            .opt("q", self.q.as_deref())
            .opt("updated_since", self.updated_since)
            .opt("online", self.online)
            .opt("group", self.group.as_deref())
            .opt("admin_id", self.admin_id.as_deref())
            .opt("template_id", self.template_id)
            .opt("node_id", self.node_id)
            .opt("inbound_id", self.inbound_id)
            .opt("endpoint_id", self.endpoint_id)
            .opt("protocol", self.protocol.as_deref())
            .opt("expires_after", self.expires_after)
            .opt("expires_before", self.expires_before)
            .opt("pending", self.pending)
            .opt("used_min", self.used_min)
            .opt("used_max", self.used_max)
            .opt("auto_reset", self.auto_reset)
            .opt("sub_fetched", self.sub_fetched)
            .opt("contact_telegram_id", self.contact_telegram_id.as_deref())
            .opt("contact_email", self.contact_email.as_deref())
            .opt("contact_phone", self.contact_phone.as_deref())
            .opt("contact_bale_id", self.contact_bale_id.as_deref())
            .opt("contact_soroush_id", self.contact_soroush_id.as_deref())
            .opt("contact_rubika_id", self.contact_rubika_id.as_deref())
    }
}

/// Which users a bulk operation or an export covers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UserSelection {
    Ids(Vec<i64>),
    /// Everyone the filter finds; paging and sorting are ignored. The panel refuses an empty
    /// filter.
    Filter(Box<GetUsersParams>),
    /// Every user the caller owns.
    All,
}

/// Filters of the audit log.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetChangesParams {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    pub q: Option<String>,
    pub actor: Option<String>,
    /// Entity type, e.g. `user`.
    pub key: Option<String>,
    pub action: Option<String>,
    /// How the change was made, e.g. `mcp`.
    pub via: Option<String>,
    pub from: Option<i64>,
    pub to: Option<i64>,
}

impl GetChangesParams {
    pub(super) fn query(&self) -> Query {
        Query::new()
            .opt("limit", self.limit)
            .opt("offset", self.offset)
            .opt("q", self.q.as_deref())
            .opt("actor", self.actor.as_deref())
            .opt("key", self.key.as_deref())
            .opt("action", self.action.as_deref())
            .opt("via", self.via.as_deref())
            .opt("from", self.from)
            .opt("to", self.to)
    }
}

/// What a backup archive carries besides the configuration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BackupContents {
    /// Traffic history, the bulk of a busy panel's database.
    pub history: bool,
    /// The audit log.
    pub audit: bool,
}

/// What a restore keeps of this installation. The panel keeps both unless told otherwise.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RestoreOptions {
    pub keep_web_settings: Option<bool>,
    pub keep_license: Option<bool>,
}

/// Time window of a traffic report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Window {
    /// The last hours, counted back from now.
    Hours(i64),
    /// Unix seconds.
    Range { start: i64, end: i64 },
}

impl Window {
    pub(super) fn query(self) -> Query {
        match self {
            Self::Hours(hours) => Query::new().set("hours", hours),
            Self::Range { start, end } => Query::new().set("start", start).set("end", end),
        }
    }
}

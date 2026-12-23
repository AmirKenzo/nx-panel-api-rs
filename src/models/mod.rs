use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

use crate::secret::Secret;

mod access;
mod addon;
mod auth;
mod backup;
mod certificate;
mod ingress;
mod misc;
mod node;
mod pool;
mod scope;
mod service;
mod settings;
mod stats;
mod sub;
mod telemetry;
mod tunnel;
mod user;
mod user_access;
mod webhook;

pub use access::*;
pub use addon::*;
pub use auth::*;
pub use backup::*;
pub use certificate::*;
pub use ingress::*;
pub use misc::*;
pub use node::*;
pub use pool::*;
pub use service::*;
pub use settings::*;
pub use stats::*;
pub use sub::*;
pub use telemetry::*;
pub use tunnel::*;
pub use user::*;
pub use user_access::*;
pub use webhook::*;

/// Fields the panel sent that this crate does not know.
pub type Extra = Map<String, Value>;

/// One page of a list route.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Page<T> {
    #[serde(
        default = "Vec::new",
        deserialize_with = "null_default",
        bound(deserialize = "T: Deserialize<'de>")
    )]
    pub items: Vec<T>,
    /// Rows in the whole selection, not just this page.
    pub total: i64,
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}

pub(crate) fn null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::deserialize(deserializer)?.unwrap_or_default())
}

use super::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BackupManifest {
    pub format: i64,
    pub panel_version: String,
    /// One of `sqlite`, `postgres`.
    pub driver: String,
    pub hwid: String,
    pub web_domain: String,
    pub basepath: String,
    pub created_at: i64,
    pub encrypted: bool,
    pub contents: Option<BackupManifestContents>,
    #[serde(deserialize_with = "null_default")]
    pub tables: Vec<BackupTable>,
    #[serde(deserialize_with = "null_default")]
    pub skipped: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BackupTable {
    pub name: String,
    pub rows: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BackupWarning {
    /// One of `version_mismatch`, `no_admins`, `unusable_ingress`, `unusable_kept_address`, `ingress_unchecked`, `hwid_mismatch`, `mtls_changed`, `node_pin_changed`, `ingress_settled`, `different_panel`, `no_history`, `no_audit`.
    pub code: String,
    pub detail: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BackupPreview {
    pub manifest: Option<BackupManifest>,
    pub encrypted: bool,
    #[serde(deserialize_with = "null_default")]
    pub tables: Vec<BackupTable>,
    #[serde(deserialize_with = "null_default")]
    pub warnings: Vec<BackupWarning>,
    pub size: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BackupRestore {
    pub manifest: Option<BackupManifest>,
    pub tables: i64,
    pub rows: i64,
    pub snapshot: String,
    pub staged: bool,
    #[serde(deserialize_with = "null_default")]
    pub kept: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub skipped_tables: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub dropped_columns: BTreeMap<String, Vec<String>>,
    pub restarting: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BackupFile {
    pub name: String,
    pub size: i64,
    pub created_at: i64,
    pub encrypted: bool,
    /// One of `backup`, `pre-restore`.
    pub kind: String,
    pub manifest: Option<BackupManifest>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BackupList {
    pub dir: String,
    #[serde(deserialize_with = "null_default")]
    pub files: Vec<BackupFile>,
    pub total: i64,
    pub bytes: i64,
    pub schedule: Option<BackupSchedule>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BackupSchedule {
    pub enabled: bool,
    pub interval_hours: i64,
    pub dir: String,
    pub keep: i64,
    pub include_history: bool,
    pub include_audit: bool,
    pub passphrase_set: bool,
    pub next_due: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupScheduleInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_hours: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_history: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_audit: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passphrase: Option<Secret>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clear_passphrase: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BackupManifestContents {
    pub history: bool,
    pub audit: bool,
}

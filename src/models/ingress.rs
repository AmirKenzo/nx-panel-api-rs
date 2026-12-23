use super::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ingress {
    pub shaped: bool,
    pub restart: bool,
    #[serde(deserialize_with = "null_default")]
    pub warnings: Vec<IngressWarning>,
    pub pending: Option<IngressPending>,
    #[serde(deserialize_with = "null_default")]
    pub listeners: Vec<IngressListener>,
    #[serde(deserialize_with = "null_default")]
    pub routes: Vec<IngressRoute>,
    #[serde(deserialize_with = "null_default")]
    pub fallbacks: Vec<IngressFallback>,
}

/// Writable half of [`Ingress`].
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct IngressInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listeners: Option<Vec<IngressListener>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub routes: Option<Vec<IngressRouteInput>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallbacks: Option<Vec<IngressFallback>>,
}

impl From<Ingress> for IngressInput {
    fn from(value: Ingress) -> Self {
        Self {
            listeners: Some(value.listeners),
            routes: Some(value.routes.into_iter().map(Into::into).collect()),
            fallbacks: Some(value.fallbacks),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct IngressListener {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listen_ip: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listen_port: Option<String>,
    /// One of empty, `none`, `self_signed`, `files`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cert_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cert_file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cert_ids: Option<Vec<i64>>,
    /// One of empty, `reject`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unknown_sni: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strict_sni: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trusted_proxies: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passthrough: Option<Vec<IngressListenerPassthrough>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<IngressListenerState>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct IngressRevision {
    pub id: i64,
    pub created_at: i64,
    pub actor: String,
    pub source: String,
    /// One of `applied`, `pending`, `reverted`, `superseded`.
    pub state: String,
    pub confirm_by: i64,
    pub ingress: Option<Ingress>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IngressListenerState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct IngressRoute {
    pub id: i64,
    pub name: String,
    #[serde(deserialize_with = "null_default")]
    pub listeners: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub hosts: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub exclude_hosts: Vec<String>,
    pub prefix: String,
    /// One of `panel`, `sub`, `api`, `metrics`, `node_install`, `static`, `redirect`, `canned`, `upstream`.
    pub service: String,
    pub panel: Option<IngressRoutePanel>,
    pub api: Option<IngressRouteApi>,
    pub reply: Option<IngressReply>,
    pub admin_id: i64,
    pub branding_id: i64,
    pub sub: Option<IngressRouteSub>,
    pub upstream: Option<IngressRouteUpstream>,
    #[serde(deserialize_with = "null_default")]
    pub allow_ips: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub headers: BTreeMap<String, String>,
    pub hsts_max_age: i64,
    pub hsts_subdomains: bool,
    pub canonical: bool,
    pub public_url: String,
    pub fallback: String,
    pub main: bool,
}

/// Writable half of [`IngressRoute`].
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IngressRouteInput {
    pub name: String,
    pub listeners: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hosts: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_hosts: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// One of `panel`, `sub`, `api`, `metrics`, `node_install`, `static`, `redirect`, `canned`, `upstream`.
    pub service: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub panel: Option<IngressRoutePanel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api: Option<IngressRouteApi>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply: Option<IngressReply>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admin_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branding_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub: Option<IngressRouteSub>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upstream: Option<IngressRouteUpstream>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_ips: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<BTreeMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hsts_max_age: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hsts_subdomains: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canonical: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback: Option<String>,
}

impl From<IngressRoute> for IngressRouteInput {
    fn from(value: IngressRoute) -> Self {
        Self {
            name: value.name,
            listeners: value.listeners,
            hosts: Some(value.hosts),
            exclude_hosts: Some(value.exclude_hosts),
            prefix: Some(value.prefix),
            service: value.service,
            panel: value.panel,
            api: value.api,
            reply: value.reply,
            admin_id: Some(value.admin_id),
            branding_id: Some(value.branding_id),
            sub: value.sub,
            upstream: value.upstream,
            allow_ips: Some(value.allow_ips),
            headers: Some(value.headers),
            hsts_max_age: Some(value.hsts_max_age),
            hsts_subdomains: Some(value.hsts_subdomains),
            canonical: Some(value.canonical),
            public_url: Some(value.public_url),
            fallback: Some(value.fallback),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Branding {
    pub id: i64,
    pub name: String,
    pub panel: Option<BrandingPanel>,
    pub sub: Option<BrandingSub>,
    #[serde(deserialize_with = "null_default")]
    pub routes: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub accounts: Vec<String>,
    pub updated_at: i64,
}

/// Writable half of [`Branding`].
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct BrandingInput {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub panel: Option<BrandingPanel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub: Option<BrandingSub>,
}

impl From<Branding> for BrandingInput {
    fn from(value: Branding) -> Self {
        Self {
            name: value.name,
            panel: value.panel,
            sub: value.sub,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BrandingView {
    pub product_name: String,
    pub palette: String,
    pub density: String,
    pub login_message: String,
    pub logo: String,
    pub favicon: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct IngressReply {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// One of `0`, `301`, `302`, `303`, `307`, `308`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_path: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<BTreeMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct IngressFallback {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// One of `static`, `redirect`, `canned`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// One of `0`, `301`, `302`, `303`, `307`, `308`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_path: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<BTreeMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IngressWarning {
    /// One of `listener`, `route`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct IngressPending {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirm_by: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IngressListenerPassthrough {
    pub sni: String,
    pub target: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct IngressRoutePanel {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_v1: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metrics: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_install: Option<bool>,
    /// One of `sudo`, `admin`, `resale`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tiers: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IngressRouteApi {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tokens: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addons: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct IngressRouteSub {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owned_only: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct IngressRouteUpstream {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preserve_host: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strip_prefix: Option<bool>,
    /// One of empty, `pin`, `skip`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pin_sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BrandingPanel {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub favicon: Option<String>,
    /// One of empty, `violet`, `ocean`, `forest`, `sunset`, `rose`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub palette: Option<String>,
    /// One of empty, `cosy`, `compact`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub density: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub login_message: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BrandingSub {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub support_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub announce: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_web_page: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfirmIngressResult {
    pub revision: i64,
    pub state: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct TestIngressRequest {
    pub listener: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sni: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ingress: Option<IngressInput>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TestIngressResult {
    /// One of `passthrough`, `route`, `redirect`, `refused`.
    pub outcome: String,
    pub route: String,
    pub service: String,
    pub path: String,
    pub redirect: String,
    pub fallback: String,
    pub target: String,
    pub strict_sni: bool,
    pub misdirected: bool,
    /// One of `listener-off`, `unknown-sni`.
    pub closed: String,
    #[serde(deserialize_with = "null_default")]
    pub steps: Vec<TestIngressResultStep>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TestIngressResultStep {
    pub route: String,
    pub outcome: String,
}

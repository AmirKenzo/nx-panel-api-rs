use super::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Plan {
    pub id: i64,
    pub name: String,
    pub desc: String,
    pub sort_order: i64,
    pub volume: i64,
    pub days: i64,
    pub on_first_use: bool,
    pub speed_limit: i64,
    pub ip_limit: i64,
    pub device_limit: i64,
    pub auto_reset: bool,
    pub reset_days: i64,
    /// One of empty, `weekly`, `monthly`, `yearly`.
    pub reset_period: String,
    pub reset_start_day: i64,
    pub reset_start_month: i64,
    /// One of empty, `jalali`.
    pub reset_calendar: String,
    pub all_templates: bool,
    #[serde(deserialize_with = "null_default")]
    pub template_ids: Vec<i64>,
    pub group: String,
    pub name_prefix: String,
    pub name_suffix: String,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Writable half of [`Plan`].
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_first_use: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_reset: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reset_days: Option<i64>,
    /// One of empty, `weekly`, `monthly`, `yearly`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reset_period: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reset_start_day: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reset_start_month: Option<i64>,
    /// One of empty, `jalali`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reset_calendar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all_templates: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_ids: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_prefix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_suffix: Option<String>,
}

impl From<Plan> for PlanInput {
    fn from(value: Plan) -> Self {
        Self {
            name: Some(value.name),
            desc: Some(value.desc),
            sort_order: Some(value.sort_order),
            volume: Some(value.volume),
            days: Some(value.days),
            on_first_use: Some(value.on_first_use),
            speed_limit: Some(value.speed_limit),
            ip_limit: Some(value.ip_limit),
            device_limit: Some(value.device_limit),
            auto_reset: Some(value.auto_reset),
            reset_days: Some(value.reset_days),
            reset_period: Some(value.reset_period),
            reset_start_day: Some(value.reset_start_day),
            reset_start_month: Some(value.reset_start_month),
            reset_calendar: Some(value.reset_calendar),
            all_templates: Some(value.all_templates),
            template_ids: Some(value.template_ids),
            group: Some(value.group),
            name_prefix: Some(value.name_prefix),
            name_suffix: Some(value.name_suffix),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Inbound {
    pub id: i64,
    pub tag: String,
    pub r#type: String,
    pub config: Value,
    pub remark: String,
    pub use_node_cert: bool,
    pub use_node_reality_target: bool,
    pub use_node_host_pool: bool,
    pub certificate_id: Option<i64>,
    pub client_config: Value,
    pub fronted_only: bool,
    pub sub_order: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Writable half of [`Inbound`].
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InboundInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_node_cert: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_node_reality_target: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_node_host_pool: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_config: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fronted_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_order: Option<i64>,
}

impl From<Inbound> for InboundInput {
    fn from(value: Inbound) -> Self {
        Self {
            tag: Some(value.tag),
            r#type: Some(value.r#type),
            config: Some(value.config),
            remark: Some(value.remark),
            use_node_cert: Some(value.use_node_cert),
            use_node_reality_target: Some(value.use_node_reality_target),
            use_node_host_pool: Some(value.use_node_host_pool),
            certificate_id: value.certificate_id,
            client_config: Some(value.client_config),
            fronted_only: Some(value.fronted_only),
            sub_order: Some(value.sub_order),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Template {
    pub id: i64,
    pub name: String,
    pub remark: String,
    pub route: Value,
    pub core: Value,
    #[serde(deserialize_with = "null_default")]
    pub inbounds: Vec<Inbound>,
    #[serde(deserialize_with = "null_default")]
    pub outbounds: Vec<Outbound>,
    #[serde(deserialize_with = "null_default")]
    pub endpoints: Vec<Endpoint>,
    #[serde(deserialize_with = "null_default")]
    pub rule_sets: Vec<RuleSet>,
    #[serde(deserialize_with = "null_default")]
    pub warnings: Vec<TemplateWarning>,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Writable half of [`Template`].
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub core: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_ids: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_ids: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint_ids: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_set_ids: Option<Vec<i64>>,
}

impl From<Template> for TemplateInput {
    fn from(value: Template) -> Self {
        Self {
            name: Some(value.name),
            remark: Some(value.remark),
            route: Some(value.route),
            core: Some(value.core),
            inbound_ids: Some(value.inbounds.iter().map(|row| row.id).collect()),
            outbound_ids: Some(value.outbounds.iter().map(|row| row.id).collect()),
            endpoint_ids: Some(value.endpoints.iter().map(|row| row.id).collect()),
            rule_set_ids: Some(value.rule_sets.iter().map(|row| row.id).collect()),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TemplateWarning {
    /// Always `warp_profile_shared`.
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nodes: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DomainFront {
    pub id: i64,
    pub label: String,
    pub address: String,
    pub port: Option<i64>,
    pub sni: String,
    pub host_header: String,
    pub alpn: Value,
    pub fingerprint: String,
    pub allow_insecure: bool,
    pub client_ip_header: String,
    pub origin_node_id: Option<i64>,
    pub enabled: bool,
    pub sort: i64,
    #[serde(deserialize_with = "null_default")]
    pub inbounds: Vec<Inbound>,
    pub warnings: Option<Vec<String>>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainFrontInput {
    pub label: String,
    pub address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sni: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_header: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alpn: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_insecure: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_ip_header: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin_node_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_ids: Option<Vec<i64>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ImportPreview {
    #[serde(deserialize_with = "null_default")]
    pub items: Vec<ImportItem>,
    #[serde(deserialize_with = "null_default")]
    pub problems: Vec<ImportProblem>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Outbound {
    pub id: i64,
    pub tag: String,
    pub r#type: String,
    pub config: Value,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Writable half of [`Outbound`].
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct OutboundInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config: Option<Value>,
}

impl From<Outbound> for OutboundInput {
    fn from(value: Outbound) -> Self {
        Self {
            tag: Some(value.tag),
            r#type: Some(value.r#type),
            config: Some(value.config),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Endpoint {
    pub id: i64,
    pub tag: String,
    pub r#type: String,
    pub config: Value,
    pub use_node_cert: bool,
    pub certificate_id: Option<i64>,
    pub client_config: Value,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Writable half of [`Endpoint`].
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EndpointInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_node_cert: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_config: Option<Value>,
}

impl From<Endpoint> for EndpointInput {
    fn from(value: Endpoint) -> Self {
        Self {
            tag: Some(value.tag),
            r#type: Some(value.r#type),
            config: Some(value.config),
            use_node_cert: Some(value.use_node_cert),
            certificate_id: value.certificate_id,
            client_config: Some(value.client_config),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PresetItem {
    pub tag: String,
    pub url: String,
    pub label: String,
    pub label_key: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PresetRoute {
    pub key: String,
    pub label: String,
    pub label_key: String,
    pub description: String,
    pub description_key: String,
    #[serde(deserialize_with = "null_default")]
    pub requires: Vec<String>,
    #[serde(deserialize_with = "null_default")]
    pub route: Extra,
    pub compose: bool,
    #[serde(deserialize_with = "null_default")]
    pub outbounds: Vec<PresetRouteOutbound>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PresetDns {
    pub key: String,
    pub label: String,
    pub label_key: String,
    pub description: String,
    pub description_key: String,
    #[serde(deserialize_with = "null_default")]
    pub dns: Extra,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PresetInbound {
    pub key: String,
    pub label: String,
    pub label_key: String,
    pub description: String,
    pub description_key: String,
    pub r#type: String,
    pub tag: String,
    pub transport: String,
    pub use_node_cert: bool,
    #[serde(deserialize_with = "null_default")]
    pub config: Extra,
    #[serde(deserialize_with = "null_default")]
    pub client_config: Extra,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PresetGroup {
    pub key: String,
    pub label: String,
    pub label_key: String,
    #[serde(deserialize_with = "null_default")]
    pub items: Vec<PresetItem>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PresetCatalogue {
    pub version: i64,
    pub rule_sets: Option<PresetCatalogueRuleSets>,
    #[serde(deserialize_with = "null_default")]
    pub inbounds: Vec<PresetInbound>,
    #[serde(deserialize_with = "null_default")]
    pub routes: Vec<PresetRoute>,
    #[serde(deserialize_with = "null_default")]
    pub dns: Vec<PresetDns>,
    #[serde(deserialize_with = "null_default")]
    pub sources: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RuleSet {
    pub id: i64,
    pub tag: String,
    pub url: String,
    pub update_interval_hours: i64,
    /// One of `binary`, `source`.
    pub format: String,
    pub available: bool,
    pub size: i64,
    pub rule_count: i64,
    pub content_hash: String,
    pub last_fetched_at: i64,
    pub last_attempt_at: i64,
    pub last_error: String,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Writable half of [`RuleSet`].
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleSetInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_interval_hours: Option<i64>,
}

impl From<RuleSet> for RuleSetInput {
    fn from(value: RuleSet) -> Self {
        Self {
            tag: Some(value.tag),
            url: Some(value.url),
            update_interval_hours: Some(value.update_interval_hours),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ImportItem {
    pub name: String,
    pub r#type: String,
    pub config: Value,
    #[serde(deserialize_with = "null_default")]
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ImportProblem {
    pub name: String,
    pub reason: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PresetRouteOutbound {
    pub tag: String,
    pub r#type: String,
    #[serde(deserialize_with = "null_default")]
    pub config: Extra,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PresetCatalogueRuleSets {
    #[serde(deserialize_with = "null_default")]
    pub countries: Vec<PresetGroup>,
    #[serde(deserialize_with = "null_default")]
    pub services: Vec<PresetItem>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct PreviewEndpointImportRequest {
    pub name: String,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<Secret>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NordCountry {
    pub id: i64,
    pub name: String,
    pub code: String,
    #[serde(deserialize_with = "null_default")]
    pub cities: Vec<NordCity>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NordCity {
    pub id: i64,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NordServer {
    pub id: i64,
    pub name: String,
    pub hostname: String,
    pub station: String,
    pub load: i64,
    pub city: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewNordImportRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_key: Option<Secret>,
    pub country: i64,
    pub hostnames: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PiaRegion {
    pub id: String,
    pub name: String,
    pub country: String,
    #[serde(deserialize_with = "null_default")]
    pub servers: Vec<PiaRegionServer>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PiaRegionServer {
    pub hostname: String,
    pub ip: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct PreviewPiaImportRequest {
    pub username: String,
    pub password: Secret,
    pub hostnames: Vec<String>,
}

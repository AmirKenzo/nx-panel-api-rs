use super::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Certificate {
    pub id: i64,
    pub node_id: i64,
    /// One of `self_signed`, `acme`, `custom`.
    pub r#type: String,
    #[serde(deserialize_with = "null_default")]
    pub sans: Vec<String>,
    /// One of empty, `http-01`, `tls-alpn-01`, `dns-01`.
    pub challenge: String,
    pub certificate: String,
    pub client: Value,
    pub public_key_sha256: String,
    pub cert_sha256: String,
    pub issuer: String,
    pub not_before: i64,
    pub not_after: i64,
    /// One of `active`, `pending`, `error`.
    pub status: String,
    pub message: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CertificateInput {
    /// One of `self_signed`, `acme`, `custom`.
    pub r#type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sans: Option<Vec<String>>,
    /// One of `http-01`, `tls-alpn-01`, `dns-01`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub challenge: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// One of empty, `cloudflare`, `arvancloud`, `selectel`, `alidns`, `tencentcloud`, `huaweicloud`, `acmedns`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_provider: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_token: Option<Secret>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<Secret>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client: Option<Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PanelCertificate {
    pub id: i64,
    pub panel_web: bool,
    pub name: String,
    /// One of `self_signed`, `acme`, `custom`.
    pub r#type: String,
    #[serde(deserialize_with = "null_default")]
    pub sans: Vec<String>,
    /// One of empty, `http-01`, `tls-alpn-01`, `dns-01`.
    pub challenge: String,
    pub email: String,
    /// One of empty, `cloudflare`, `arvancloud`, `selectel`, `alidns`, `tencentcloud`, `huaweicloud`, `acmedns`.
    pub dns_provider: String,
    pub obtain_node_id: Option<i64>,
    pub certificate: String,
    pub client: Value,
    pub public_key_sha256: String,
    pub cert_sha256: String,
    pub issuer: String,
    pub not_before: i64,
    pub not_after: i64,
    /// One of `active`, `pending`, `error`.
    pub status: String,
    pub message: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CertificateCheck {
    pub sans: Vec<String>,
    /// One of `http-01`, `tls-alpn-01`, `dns-01`.
    pub challenge: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_id: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CertificateCheckResult {
    #[serde(deserialize_with = "null_default")]
    pub warnings: Vec<ReachWarning>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReachWarning {
    pub name: String,
    /// One of `unresolved`, `cdn`, `elsewhere`.
    pub code: String,
    pub cdn: String,
    #[serde(deserialize_with = "null_default")]
    pub addresses: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelCertificateInput {
    pub name: String,
    /// One of `self_signed`, `acme`, `custom`.
    pub r#type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sans: Option<Vec<String>>,
    /// One of `http-01`, `tls-alpn-01`, `dns-01`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub challenge: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// One of empty, `cloudflare`, `arvancloud`, `selectel`, `alidns`, `tencentcloud`, `huaweicloud`, `acmedns`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_provider: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_token: Option<Secret>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub obtain_node_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<Secret>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client: Option<Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MtlsCertificate {
    pub certificate: String,
}

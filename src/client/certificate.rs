use super::*;

impl NxClient {
    /// Look at the names of an ACME issuance before asking the CA.
    ///
    /// `POST /certificates/check`
    pub async fn check_certificate_names(
        &self,
        body: &CertificateCheck,
    ) -> NxResult<CertificateCheckResult> {
        self.send(
            Method::POST,
            &["certificates", "check"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// List panel certificates (shared TLS certs assignable to inbounds/endpoints, usable as node fallbacks).
    ///
    /// `GET /certificates`
    pub async fn get_certificates(&self, params: &ListParams) -> NxResult<Page<PanelCertificate>> {
        self.send(Method::GET, &["certificates"], &params.query(), None)
            .await?
            .decode()
    }

    /// Define a panel certificate and issue it (self-signed locally, ACME via the designated node).
    ///
    /// `POST /certificates`
    pub async fn create_certificate(
        &self,
        body: &PanelCertificateInput,
    ) -> NxResult<PanelCertificate> {
        self.send(
            Method::POST,
            &["certificates"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Update a panel certificate (a pure rename keeps the PEM; parameter changes reissue it and resync using nodes).
    ///
    /// `PUT /certificates/{id}`
    pub async fn update_certificate(
        &self,
        id: i64,
        body: &PanelCertificateInput,
    ) -> NxResult<PanelCertificate> {
        self.send(
            Method::PUT,
            &["certificates", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Delete a panel certificate, clearing assignments/fallbacks and resyncing the nodes that used it.
    ///
    /// `DELETE /certificates/{id}`
    pub async fn delete_certificate(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["certificates", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Reissue the panel certificate with its stored parameters and resync using nodes.
    ///
    /// `POST /certificates/{id}/renew`
    pub async fn renew_certificate(&self, id: i64) -> NxResult<PanelCertificate> {
        self.send(
            Method::POST,
            &["certificates", &id.to_string(), "renew"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// The node's active managed TLS certificate. `None` when it has none.
    ///
    /// `GET /nodes/{id}/certificate`
    pub async fn get_node_certificate(&self, id: i64) -> NxResult<Option<Certificate>> {
        self.send(
            Method::GET,
            &["nodes", &id.to_string(), "certificate"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Issue (self-signed) or obtain (ACME) the node's certificate.
    ///
    /// `POST /nodes/{id}/certificate`
    pub async fn create_node_certificate(
        &self,
        id: i64,
        body: &CertificateInput,
    ) -> NxResult<Certificate> {
        self.send(
            Method::POST,
            &["nodes", &id.to_string(), "certificate"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Remove the node's managed certificate (inbounds fall back to inline).
    ///
    /// `DELETE /nodes/{id}/certificate`
    pub async fn delete_node_certificate(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["nodes", &id.to_string(), "certificate"],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Reissue the node's certificate with its stored parameters.
    ///
    /// `POST /nodes/{id}/certificate/renew`
    pub async fn renew_node_certificate(&self, id: i64) -> NxResult<Certificate> {
        self.send(
            Method::POST,
            &["nodes", &id.to_string(), "certificate", "renew"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Update the node certificate's client-side TLS template (no reissue, no resync).
    ///
    /// `PUT /nodes/{id}/certificate/client`
    pub async fn set_node_certificate_client(
        &self,
        id: i64,
        client: &Value,
    ) -> NxResult<Certificate> {
        self.send(
            Method::PUT,
            &["nodes", &id.to_string(), "certificate", "client"],
            &Query::new(),
            Some(json_body(&json!({ "client": client }))?),
        )
        .await?
        .decode()
    }

    /// The Panel mTLS client certificate (PEM).
    ///
    /// `GET /mtls/certificate`
    pub async fn get_mtls_certificate(&self) -> NxResult<MtlsCertificate> {
        self.send(Method::GET, &["mtls", "certificate"], &Query::new(), None)
            .await?
            .decode()
    }
}

use super::*;

impl NxClient {
    /// The panel's listeners, routes and fallbacks (sudo).
    ///
    /// `GET /ingress`
    pub async fn get_ingress(&self) -> NxResult<Ingress> {
        self.send(Method::GET, &["ingress"], &Query::new(), None)
            .await?
            .decode()
    }

    /// Replace the panel's listeners, routes and fallbacks (sudo).
    ///
    /// `PUT /ingress`
    ///
    /// Replaces the whole row: start from `IngressInput::from` of the current one.
    pub async fn update_ingress(&self, body: &IngressInput) -> NxResult<Ingress> {
        self.send(
            Method::PUT,
            &["ingress"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Confirm a change to the ingress (public, by its token).
    ///
    /// `POST /ingress/confirm`
    pub async fn confirm_ingress(&self, token: &str) -> NxResult<ConfirmIngressResult> {
        self.send(
            Method::POST,
            &["ingress", "confirm"],
            &Query::new(),
            Some(json_body(&json!({ "token": token }))?),
        )
        .await?
        .decode()
    }

    /// What a request would get from the ingress, and why (sudo).
    ///
    /// `POST /ingress/test`
    pub async fn test_ingress(&self, body: &TestIngressRequest) -> NxResult<TestIngressResult> {
        self.send(
            Method::POST,
            &["ingress", "test"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// The ingress's history (sudo).
    ///
    /// `GET /ingress/revisions`
    pub async fn get_ingress_revisions(&self) -> NxResult<Vec<IngressRevision>> {
        self.send(Method::GET, &["ingress", "revisions"], &Query::new(), None)
            .await?
            .decode_list()
    }

    /// One revision and the ingress it left (sudo).
    ///
    /// `GET /ingress/revisions/{id}`
    pub async fn get_ingress_revision(&self, id: i64) -> NxResult<IngressRevision> {
        self.send(
            Method::GET,
            &["ingress", "revisions", &id.to_string()],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Put an earlier ingress back (sudo).
    ///
    /// `POST /ingress/revisions/{id}/restore`
    pub async fn restore_ingress_revision(&self, id: i64) -> NxResult<Ingress> {
        self.send(
            Method::POST,
            &["ingress", "revisions", &id.to_string(), "restore"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Every branding (sudo).
    ///
    /// `GET /brandings`
    pub async fn get_brandings(&self) -> NxResult<Vec<Branding>> {
        self.send(Method::GET, &["brandings"], &Query::new(), None)
            .await?
            .decode_list()
    }

    /// Create a branding (sudo).
    ///
    /// `POST /brandings`
    pub async fn create_branding(&self, body: &BrandingInput) -> NxResult<Branding> {
        self.send(
            Method::POST,
            &["brandings"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Replace a branding (sudo).
    ///
    /// `PUT /brandings/{id}`
    ///
    /// Replaces the whole row: start from `BrandingInput::from` of the current one.
    pub async fn update_branding(&self, id: i64, body: &BrandingInput) -> NxResult<Branding> {
        self.send(
            Method::PUT,
            &["brandings", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Delete a branding (sudo).
    ///
    /// `DELETE /brandings/{id}`
    pub async fn delete_branding(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["brandings", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// The admin panel's look on this address (public).
    ///
    /// `GET /branding`
    pub async fn get_branding(&self) -> NxResult<BrandingView> {
        self.send(Method::GET, &["branding"], &Query::new(), None)
            .await?
            .decode()
    }
}

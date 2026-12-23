use super::*;

impl NxClient {
    /// Path-telemetry samples the nodes drained since a cursor (sudo; telemetry:read).
    ///
    /// `GET /telemetry/paths`
    pub async fn get_path_telemetry(
        &self,
        since: Option<i64>,
        limit: Option<i64>,
    ) -> NxResult<PathTelemetryPage> {
        self.send(
            Method::GET,
            &["telemetry", "paths"],
            &Query::new().opt("since", since).opt("limit", limit),
            None,
        )
        .await?
        .decode()
    }

    /// Store the link-ordering document (sudo; telemetry:write).
    ///
    /// `PUT /subscriptions/order-hints`
    pub async fn set_order_hints(&self, body: &OrderHints) -> NxResult<OrderHintsStored> {
        self.send(
            Method::PUT,
            &["subscriptions", "order-hints"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Register the key an addon contributes path telemetry with (sudo; telemetry:write).
    ///
    /// `PUT /telemetry/contributor-key`
    pub async fn set_contributor_key(
        &self,
        public_key: &str,
        proof: &str,
    ) -> NxResult<ContributorKey> {
        self.send(
            Method::PUT,
            &["telemetry", "contributor-key"],
            &Query::new(),
            Some(json_body(
                &json!({ "public_key": public_key, "proof": proof }),
            )?),
        )
        .await?
        .decode()
    }

    /// Remove the contributor key (sudo; telemetry:write).
    ///
    /// `DELETE /telemetry/contributor-key`
    pub async fn delete_contributor_key(&self) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["telemetry", "contributor-key"],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }
}

use super::*;

impl NxClient {
    /// The event catalog.
    ///
    /// `GET /events`
    pub async fn get_events(&self) -> NxResult<Vec<EventInfo>> {
        self.send(Method::GET, &["events"], &Query::new(), None)
            .await?
            .decode_list()
    }

    /// The event subscribers (sudo).
    ///
    /// `GET /webhooks`
    pub async fn get_webhooks(&self) -> NxResult<Vec<Webhook>> {
        self.send(Method::GET, &["webhooks"], &Query::new(), None)
            .await?
            .decode_list()
    }

    /// Add a subscriber (sudo).
    ///
    /// `POST /webhooks`
    pub async fn create_webhook(&self, body: &WebhookInput) -> NxResult<Webhook> {
        self.send(
            Method::POST,
            &["webhooks"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Update a subscriber (sudo).
    ///
    /// `PUT /webhooks/{id}`
    pub async fn update_webhook(&self, id: i64, body: &WebhookInput) -> NxResult<Webhook> {
        self.send(
            Method::PUT,
            &["webhooks", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Remove a subscriber and its delivery log (sudo).
    ///
    /// `DELETE /webhooks/{id}`
    pub async fn delete_webhook(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["webhooks", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Rotate the signing secret (sudo).
    ///
    /// `POST /webhooks/{id}/secret`
    pub async fn rotate_webhook_secret(&self, id: i64) -> NxResult<Webhook> {
        self.send(
            Method::POST,
            &["webhooks", &id.to_string(), "secret"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Send a test event now (sudo).
    ///
    /// `POST /webhooks/{id}/ping`
    pub async fn ping_webhook(&self, id: i64) -> NxResult<EventDelivery> {
        self.send(
            Method::POST,
            &["webhooks", &id.to_string(), "ping"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// A subscriber's delivery log, newest first (sudo).
    ///
    /// `GET /webhooks/{id}/deliveries`
    pub async fn get_webhook_deliveries(
        &self,
        id: i64,
        limit: Option<i64>,
    ) -> NxResult<Vec<EventDelivery>> {
        self.send(
            Method::GET,
            &["webhooks", &id.to_string(), "deliveries"],
            &Query::new().opt("limit", limit),
            None,
        )
        .await?
        .decode_list()
    }

    /// Queue a delivery again (sudo).
    ///
    /// `POST /webhooks/{id}/deliveries/{did}/redeliver`
    pub async fn redeliver_webhook(&self, id: i64, delivery_id: i64) -> NxResult<()> {
        self.send(
            Method::POST,
            &[
                "webhooks",
                &id.to_string(),
                "deliveries",
                &delivery_id.to_string(),
                "redeliver",
            ],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }
}

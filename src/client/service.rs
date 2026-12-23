use super::*;

impl NxClient {
    /// The panel services (sudo).
    ///
    /// `GET /services`
    pub async fn get_services(&self) -> NxResult<Vec<PanelService>> {
        self.send(Method::GET, &["services"], &Query::new(), None)
            .await?
            .decode_list()
    }

    /// Configure a service, switch it on or off (sudo).
    ///
    /// `PUT /services/{key}`
    pub async fn update_service(
        &self,
        key: &str,
        body: &PanelServiceInput,
    ) -> NxResult<PanelService> {
        self.send(
            Method::PUT,
            &["services", key],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Test a service with its stored settings (sudo).
    ///
    /// `POST /services/{key}/test`
    pub async fn test_service(&self, key: &str) -> NxResult<ServiceTestResult> {
        self.send(
            Method::POST,
            &["services", key, "test"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// The caller's own Telegram chats (session only).
    ///
    /// `GET /me/telegram`
    pub async fn get_my_telegram(&self) -> NxResult<MyTelegram> {
        self.send(Method::GET, &["me", "telegram"], &Query::new(), None)
            .await?
            .decode()
    }

    /// The events the caller's chat can be given (session only).
    ///
    /// `GET /me/telegram/events`
    pub async fn get_my_telegram_events(&self, lang: Option<&str>) -> NxResult<Vec<NoticeEvent>> {
        self.send(
            Method::GET,
            &["me", "telegram", "events"],
            &Query::new().opt("lang", lang),
            None,
        )
        .await?
        .decode_list()
    }

    /// Issue a pairing code for the caller's own account (session only).
    ///
    /// `POST /me/telegram/pair`
    pub async fn pair_my_telegram(
        &self,
        body: &PairMyTelegramRequest,
    ) -> NxResult<TelegramPairing> {
        self.send(
            Method::POST,
            &["me", "telegram", "pair"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Where the caller's own pairing code stands (session only).
    ///
    /// `GET /me/telegram/pair/{code}`
    pub async fn get_my_telegram_pairing(&self, code: &str) -> NxResult<TelegramPairing> {
        self.send(
            Method::GET,
            &["me", "telegram", "pair", code],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Narrow, switch or re-language one of the caller's chats (session only).
    ///
    /// `PUT /me/telegram/chats/{id}`
    pub async fn update_my_telegram_chat(
        &self,
        id: i64,
        body: &UpdateMyTelegramChatRequest,
    ) -> NxResult<TelegramChat> {
        self.send(
            Method::PUT,
            &["me", "telegram", "chats", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Unpair one of the caller's chats (session only).
    ///
    /// `DELETE /me/telegram/chats/{id}`
    pub async fn delete_my_telegram_chat(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["me", "telegram", "chats", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// The delivery log of one of the caller's chats, newest first (session only).
    ///
    /// `GET /me/telegram/chats/{id}/deliveries`
    pub async fn get_my_telegram_deliveries(
        &self,
        id: i64,
        limit: Option<i64>,
    ) -> NxResult<Vec<EventDelivery>> {
        self.send(
            Method::GET,
            &["me", "telegram", "chats", &id.to_string(), "deliveries"],
            &Query::new().opt("limit", limit),
            None,
        )
        .await?
        .decode_list()
    }

    /// Send one of the chat's notices again (session only).
    ///
    /// `POST /me/telegram/chats/{id}/deliveries/{did}/redeliver`
    pub async fn redeliver_my_telegram(&self, id: i64, delivery_id: i64) -> NxResult<()> {
        self.send(
            Method::POST,
            &[
                "me",
                "telegram",
                "chats",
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

    /// Issue a code that pairs a Telegram chat to an account (sudo).
    ///
    /// `POST /services/telegram/pair`
    pub async fn pair_telegram(&self, body: &PairTelegramRequest) -> NxResult<TelegramPairing> {
        self.send(
            Method::POST,
            &["services", "telegram", "pair"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Where a pairing code stands (sudo).
    ///
    /// `GET /services/telegram/pair/{code}`
    pub async fn get_telegram_pairing(&self, code: &str) -> NxResult<TelegramPairing> {
        self.send(
            Method::GET,
            &["services", "telegram", "pair", code],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// The events a chat can be given, for the pickers (sudo).
    ///
    /// `GET /services/telegram/events`
    pub async fn get_telegram_events(
        &self,
        lang: Option<&str>,
        admin_id: Option<i64>,
    ) -> NxResult<Vec<NoticeEvent>> {
        self.send(
            Method::GET,
            &["services", "telegram", "events"],
            &Query::new().opt("lang", lang).opt("adminId", admin_id),
            None,
        )
        .await?
        .decode_list()
    }

    /// The paired Telegram chats (sudo).
    ///
    /// `GET /services/telegram/chats`
    pub async fn get_telegram_chats(&self) -> NxResult<Vec<TelegramChat>> {
        self.send(
            Method::GET,
            &["services", "telegram", "chats"],
            &Query::new(),
            None,
        )
        .await?
        .decode_list()
    }

    /// Narrow what a chat hears, switch it, or change its language (sudo).
    ///
    /// `PUT /services/telegram/chats/{id}`
    pub async fn update_telegram_chat(
        &self,
        id: i64,
        body: &UpdateTelegramChatRequest,
    ) -> NxResult<TelegramChat> {
        self.send(
            Method::PUT,
            &["services", "telegram", "chats", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Unpair a chat (sudo).
    ///
    /// `DELETE /services/telegram/chats/{id}`
    pub async fn delete_telegram_chat(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["services", "telegram", "chats", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Send the test message to one chat now (sudo).
    ///
    /// `POST /services/telegram/chats/{id}/test`
    pub async fn test_telegram_chat(&self, id: i64) -> NxResult<EventDelivery> {
        self.send(
            Method::POST,
            &["services", "telegram", "chats", &id.to_string(), "test"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// A chat's delivery log, newest first (sudo).
    ///
    /// `GET /services/telegram/chats/{id}/deliveries`
    pub async fn get_telegram_deliveries(
        &self,
        id: i64,
        limit: Option<i64>,
    ) -> NxResult<Vec<EventDelivery>> {
        self.send(
            Method::GET,
            &[
                "services",
                "telegram",
                "chats",
                &id.to_string(),
                "deliveries",
            ],
            &Query::new().opt("limit", limit),
            None,
        )
        .await?
        .decode_list()
    }

    /// Send one of the chat's notices again (sudo).
    ///
    /// `POST /services/telegram/chats/{id}/deliveries/{did}/redeliver`
    pub async fn redeliver_telegram(&self, id: i64, delivery_id: i64) -> NxResult<()> {
        self.send(
            Method::POST,
            &[
                "services",
                "telegram",
                "chats",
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

    /// The events an address can be given, for the pickers (sudo).
    ///
    /// `GET /services/email/events`
    pub async fn get_email_events(
        &self,
        lang: Option<&str>,
        admin_id: Option<i64>,
    ) -> NxResult<Vec<NoticeEvent>> {
        self.send(
            Method::GET,
            &["services", "email", "events"],
            &Query::new().opt("lang", lang).opt("adminId", admin_id),
            None,
        )
        .await?
        .decode_list()
    }

    /// The confirmed email addresses (sudo).
    ///
    /// `GET /services/email/recipients`
    pub async fn get_email_recipients(&self) -> NxResult<Vec<EmailRecipient>> {
        self.send(
            Method::GET,
            &["services", "email", "recipients"],
            &Query::new(),
            None,
        )
        .await?
        .decode_list()
    }

    /// Mail a confirmation code to an address for an account (sudo).
    ///
    /// `POST /services/email/recipients`
    pub async fn create_email_recipient(
        &self,
        body: &CreateEmailRecipientRequest,
    ) -> NxResult<EmailPending> {
        self.send(
            Method::POST,
            &["services", "email", "recipients"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Confirm an address with the code mailed to it (sudo).
    ///
    /// `POST /services/email/recipients/confirm`
    pub async fn confirm_email_recipient(&self, id: &str, code: &str) -> NxResult<EmailRecipient> {
        self.send(
            Method::POST,
            &["services", "email", "recipients", "confirm"],
            &Query::new(),
            Some(json_body(&json!({ "id": id, "code": code }))?),
        )
        .await?
        .decode()
    }

    /// Narrow what an address hears, switch it, or change its language (sudo).
    ///
    /// `PUT /services/email/recipients/{id}`
    pub async fn update_email_recipient(
        &self,
        id: i64,
        body: &EmailRecipientInput,
    ) -> NxResult<EmailRecipient> {
        self.send(
            Method::PUT,
            &["services", "email", "recipients", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Remove an address (sudo).
    ///
    /// `DELETE /services/email/recipients/{id}`
    pub async fn delete_email_recipient(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["services", "email", "recipients", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Mail the test notice to one address now (sudo).
    ///
    /// `POST /services/email/recipients/{id}/test`
    pub async fn test_email_recipient(&self, id: i64) -> NxResult<EventDelivery> {
        self.send(
            Method::POST,
            &["services", "email", "recipients", &id.to_string(), "test"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// An address's delivery log, newest first (sudo).
    ///
    /// `GET /services/email/recipients/{id}/deliveries`
    pub async fn get_email_deliveries(
        &self,
        id: i64,
        limit: Option<i64>,
    ) -> NxResult<Vec<EventDelivery>> {
        self.send(
            Method::GET,
            &[
                "services",
                "email",
                "recipients",
                &id.to_string(),
                "deliveries",
            ],
            &Query::new().opt("limit", limit),
            None,
        )
        .await?
        .decode_list()
    }

    /// Send one of the address's notices again (sudo).
    ///
    /// `POST /services/email/recipients/{id}/deliveries/{did}/redeliver`
    pub async fn redeliver_email(&self, id: i64, delivery_id: i64) -> NxResult<()> {
        self.send(
            Method::POST,
            &[
                "services",
                "email",
                "recipients",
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

    /// The caller's own email addresses (session only).
    ///
    /// `GET /me/email`
    pub async fn get_my_email(&self) -> NxResult<MyEmail> {
        self.send(Method::GET, &["me", "email"], &Query::new(), None)
            .await?
            .decode()
    }

    /// The events the caller's address can be given (session only).
    ///
    /// `GET /me/email/events`
    pub async fn get_my_email_events(&self, lang: Option<&str>) -> NxResult<Vec<NoticeEvent>> {
        self.send(
            Method::GET,
            &["me", "email", "events"],
            &Query::new().opt("lang", lang),
            None,
        )
        .await?
        .decode_list()
    }

    /// Mail a confirmation code to the caller's own address (session only).
    ///
    /// `POST /me/email/recipients`
    pub async fn create_my_email_recipient(
        &self,
        body: &CreateMyEmailRecipientRequest,
    ) -> NxResult<EmailPending> {
        self.send(
            Method::POST,
            &["me", "email", "recipients"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Confirm the caller's own address (session only).
    ///
    /// `POST /me/email/recipients/confirm`
    pub async fn confirm_my_email_recipient(
        &self,
        id: &str,
        code: &str,
    ) -> NxResult<EmailRecipient> {
        self.send(
            Method::POST,
            &["me", "email", "recipients", "confirm"],
            &Query::new(),
            Some(json_body(&json!({ "id": id, "code": code }))?),
        )
        .await?
        .decode()
    }

    /// Narrow, switch or re-language one of the caller's addresses (session only).
    ///
    /// `PUT /me/email/recipients/{id}`
    pub async fn update_my_email_recipient(
        &self,
        id: i64,
        body: &EmailRecipientInput,
    ) -> NxResult<EmailRecipient> {
        self.send(
            Method::PUT,
            &["me", "email", "recipients", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Remove one of the caller's addresses (session only).
    ///
    /// `DELETE /me/email/recipients/{id}`
    pub async fn delete_my_email_recipient(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["me", "email", "recipients", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// The delivery log of one of the caller's addresses, newest first (session only).
    ///
    /// `GET /me/email/recipients/{id}/deliveries`
    pub async fn get_my_email_deliveries(
        &self,
        id: i64,
        limit: Option<i64>,
    ) -> NxResult<Vec<EventDelivery>> {
        self.send(
            Method::GET,
            &["me", "email", "recipients", &id.to_string(), "deliveries"],
            &Query::new().opt("limit", limit),
            None,
        )
        .await?
        .decode_list()
    }

    /// Send one of the address's notices again (session only).
    ///
    /// `POST /me/email/recipients/{id}/deliveries/{did}/redeliver`
    pub async fn redeliver_my_email(&self, id: i64, delivery_id: i64) -> NxResult<()> {
        self.send(
            Method::POST,
            &[
                "me",
                "email",
                "recipients",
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

    /// The kinds of sign-in provider and the settings each takes (a main admin's login; an API token is 403).
    ///
    /// `GET /services/oidc/presets`
    pub async fn get_oidc_presets(&self) -> NxResult<Vec<OidcPreset>> {
        self.send(
            Method::GET,
            &["services", "oidc", "presets"],
            &Query::new(),
            None,
        )
        .await?
        .decode_list()
    }

    /// The sign-in providers (a main admin's login; an API token is 403).
    ///
    /// `GET /services/oidc/providers`
    pub async fn get_oidc_providers(&self) -> NxResult<Vec<SsoProvider>> {
        self.send(
            Method::GET,
            &["services", "oidc", "providers"],
            &Query::new(),
            None,
        )
        .await?
        .decode_list()
    }

    /// Add a sign-in provider (a main admin's login; an API token is 403).
    ///
    /// `POST /services/oidc/providers`
    pub async fn create_oidc_provider(&self, body: &SsoProviderInput) -> NxResult<SsoProvider> {
        self.send(
            Method::POST,
            &["services", "oidc", "providers"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Change a sign-in provider (a main admin's login; an API token is 403).
    ///
    /// `PUT /services/oidc/providers/{id}`
    pub async fn update_oidc_provider(
        &self,
        id: i64,
        body: &SsoProviderInput,
    ) -> NxResult<SsoProvider> {
        self.send(
            Method::PUT,
            &["services", "oidc", "providers", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Remove a sign-in provider and the identities linked through it (a main admin's login; an API token is 403).
    ///
    /// `DELETE /services/oidc/providers/{id}`
    pub async fn delete_oidc_provider(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["services", "oidc", "providers", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Check a provider with its saved settings (a main admin's login; an API token is 403).
    ///
    /// `POST /services/oidc/providers/{id}/test`
    pub async fn test_oidc_provider(&self, id: i64) -> NxResult<ServiceTestResult> {
        self.send(
            Method::POST,
            &["services", "oidc", "providers", &id.to_string(), "test"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Every linked identity, with its account (a main admin's login; an API token is 403).
    ///
    /// `GET /services/oidc/links`
    pub async fn get_oidc_links(&self) -> NxResult<Vec<SsoLink>> {
        self.send(
            Method::GET,
            &["services", "oidc", "links"],
            &Query::new(),
            None,
        )
        .await?
        .decode_list()
    }

    /// Unlink any account's identity (a main admin's login; an API token is 403).
    ///
    /// `DELETE /services/oidc/links/{id}`
    pub async fn delete_oidc_link(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["services", "oidc", "links", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }
}

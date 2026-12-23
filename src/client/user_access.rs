use super::*;

impl NxClient {
    /// The values a config filter's dropdowns offer.
    ///
    /// `GET /users/config-filter/options`
    pub async fn get_config_filter_options(&self) -> NxResult<ConfigFilterOptions> {
        self.send(
            Method::GET,
            &["users", "config-filter", "options"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Which of an account's configs a filter allows.
    ///
    /// `POST /users/config-filter/preview`
    pub async fn preview_config_filter(
        &self,
        body: &PreviewConfigFilterRequest,
    ) -> NxResult<PreviewConfigFilterResult> {
        self.send(
            Method::POST,
            &["users", "config-filter", "preview"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// List the accounts a user can be owned by.
    ///
    /// `GET /users/owners`
    pub async fn get_user_owners(&self) -> NxResult<Vec<UserOwner>> {
        self.send(Method::GET, &["users", "owners"], &Query::new(), None)
            .await?
            .decode_list()
    }

    /// Where the user is connected from right now.
    ///
    /// `GET /users/{id}/addresses`
    pub async fn get_user_addresses(&self, id: i64) -> NxResult<UserAddresses> {
        self.send(
            Method::GET,
            &["users", &id.to_string(), "addresses"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Where the user is connected right now, per node and inbound.
    ///
    /// `GET /users/{id}/connections`
    pub async fn get_user_connections(&self, id: i64) -> NxResult<UserConnections> {
        self.send(
            Method::GET,
            &["users", &id.to_string(), "connections"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Drop the user's live connections.
    ///
    /// `POST /users/{id}/connections/close`
    pub async fn close_user_connections(
        &self,
        id: i64,
        body: &CloseConnsFilter,
    ) -> NxResult<CloseConnsResult> {
        self.send(
            Method::POST,
            &["users", &id.to_string(), "connections", "close"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Dedicated-app client configs (OpenVPN .ovpn / OpenConnect info / WireGuard template / IKEv2 profiles / SSTP script) across the user's nodes.
    ///
    /// `GET /users/{id}/app-configs`
    pub async fn get_user_app_configs(&self, id: i64) -> NxResult<UserAppConfigs> {
        self.send(
            Method::GET,
            &["users", &id.to_string(), "app-configs"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }
}

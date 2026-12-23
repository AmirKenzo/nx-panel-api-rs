use super::*;

impl NxClient {
    /// The subscription domains an account may have (sudo only).
    ///
    /// `GET /admins/sub-domains`
    pub async fn get_admin_sub_domains(&self, admin: Option<i64>) -> NxResult<AdminSubDomains> {
        self.send(
            Method::GET,
            &["admins", "sub-domains"],
            &Query::new().opt("admin", admin),
            None,
        )
        .await?
        .decode()
    }

    /// The caller's own AI connections (a login only).
    ///
    /// `GET /me/oauth/grants`
    pub async fn get_my_oauth_grants(&self) -> NxResult<Vec<OauthGrant>> {
        self.send(Method::GET, &["me", "oauth", "grants"], &Query::new(), None)
            .await?
            .decode_list()
    }

    /// Disconnect one of the caller's AI connections.
    ///
    /// `DELETE /me/oauth/grants/{id}`
    pub async fn delete_my_oauth_grant(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["me", "oauth", "grants", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Every account's AI connections (main admin).
    ///
    /// `GET /oauth/grants`
    pub async fn get_oauth_grants(&self, admin_id: Option<i64>) -> NxResult<Vec<OauthGrant>> {
        self.send(
            Method::GET,
            &["oauth", "grants"],
            &Query::new().opt("admin_id", admin_id),
            None,
        )
        .await?
        .decode_list()
    }

    /// Disconnect any account's AI connection (main admin, re-confirmed).
    ///
    /// `DELETE /oauth/grants/{id}`
    pub async fn delete_oauth_grant(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["oauth", "grants", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// List roles (sudo only).
    ///
    /// `GET /roles`
    pub async fn get_roles(&self, params: &ListParams) -> NxResult<Page<Role>> {
        self.send(Method::GET, &["roles"], &params.query(), None)
            .await?
            .decode()
    }

    /// Create a role (sudo only).
    ///
    /// `POST /roles`
    pub async fn create_role(&self, body: &RoleInput) -> NxResult<Role> {
        self.send(
            Method::POST,
            &["roles"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Update a role (sudo only).
    ///
    /// `PUT /roles/{id}`
    ///
    /// Replaces the whole row: start from `RoleInput::from` of the current one.
    pub async fn update_role(&self, id: i64, body: &RoleInput) -> NxResult<Role> {
        self.send(
            Method::PUT,
            &["roles", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Delete a role (sudo only).
    ///
    /// `DELETE /roles/{id}`
    pub async fn delete_role(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["roles", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// List admins (sudo only).
    ///
    /// `GET /admins`
    pub async fn get_admins(&self, params: &ListParams) -> NxResult<Page<Admin>> {
        self.send(Method::GET, &["admins"], &params.query(), None)
            .await?
            .decode()
    }

    /// Create an admin (sudo only).
    ///
    /// `POST /admins`
    pub async fn create_admin(&self, body: &CreateAdminRequest) -> NxResult<Admin> {
        self.send(
            Method::POST,
            &["admins"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Update an admin's username/role (sudo only).
    ///
    /// `PUT /admins/{id}`
    pub async fn update_admin(&self, id: i64, body: &UpdateAdminRequest) -> NxResult<AdminUpdated> {
        self.send(
            Method::PUT,
            &["admins", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Delete an admin (sudo only).
    ///
    /// `DELETE /admins/{id}`
    pub async fn delete_admin(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["admins", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Hand the panel to another main admin (the owner's login only; an API token is 403).
    ///
    /// `POST /admins/{id}/owner`
    pub async fn transfer_panel_ownership(&self, id: i64) -> NxResult<Admin> {
        self.send(
            Method::POST,
            &["admins", &id.to_string(), "owner"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Reset an admin's password (sudo only).
    ///
    /// `PUT /admins/{id}/password`
    pub async fn reset_admin_password(&self, id: i64, password: &str) -> NxResult<()> {
        self.send(
            Method::PUT,
            &["admins", &id.to_string(), "password"],
            &Query::new(),
            Some(json_body(&json!({ "password": password }))?),
        )
        .await
        .map(|_| ())
    }

    /// End every login session of an admin (sudo; another account only when the caller holds every scope of its role, 403 otherwise).
    ///
    /// `DELETE /admins/{id}/sessions`
    pub async fn delete_admin_sessions(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["admins", &id.to_string(), "sessions"],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// The scope vocabulary, and the scope each route demands.
    ///
    /// `GET /scopes`
    pub async fn get_scopes(&self) -> NxResult<Scopes> {
        self.send(Method::GET, &["scopes"], &Query::new(), None)
            .await?
            .decode()
    }

    /// List third-party API tokens (sudo only).
    ///
    /// `GET /tokens`
    pub async fn get_tokens(&self, params: &ListParams) -> NxResult<Page<ApiToken>> {
        self.send(Method::GET, &["tokens"], &params.query(), None)
            .await?
            .decode()
    }

    /// Create a third-party API token (sudo only).
    ///
    /// `POST /tokens`
    pub async fn create_token(&self, body: &CreateTokenRequest) -> NxResult<ApiToken> {
        self.send(
            Method::POST,
            &["tokens"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Delete a third-party API token (sudo only).
    ///
    /// `DELETE /tokens/{id}`
    pub async fn delete_token(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["tokens", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Create a single-use node-install token (sudo only).
    ///
    /// `POST /tokens/node-install`
    pub async fn create_node_install_token(
        &self,
        body: &CreateNodeInstallTokenRequest,
    ) -> NxResult<InstallToken> {
        self.send(
            Method::POST,
            &["tokens", "node-install"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Purge audit records (sudo only).
    ///
    /// `DELETE /changes`
    pub async fn delete_changes(&self, before: Option<i64>) -> NxResult<DeleteChangesResult> {
        self.send(
            Method::DELETE,
            &["changes"],
            &Query::new().opt("before", before),
            None,
        )
        .await?
        .decode()
    }

    /// Distinct actors, entity types, actions and vias in the audit log (sudo only).
    ///
    /// `GET /changes/facets`
    pub async fn get_change_facets(&self) -> NxResult<ChangeFacets> {
        self.send(Method::GET, &["changes", "facets"], &Query::new(), None)
            .await?
            .decode()
    }

    /// The login ban list (sudo).
    ///
    /// `GET /bans`
    pub async fn get_bans(&self) -> NxResult<Vec<IpBan>> {
        self.send(Method::GET, &["bans"], &Query::new(), None)
            .await?
            .decode_list()
    }

    /// Ban an address or a prefix (sudo).
    ///
    /// `POST /bans`
    pub async fn create_ban(&self, body: &CreateBanRequest) -> NxResult<IpBan> {
        self.send(
            Method::POST,
            &["bans"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Lift a ban (sudo).
    ///
    /// `DELETE /bans/{id}`
    pub async fn delete_ban(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["bans", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }
}

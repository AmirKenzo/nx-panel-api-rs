use super::*;

impl NxClient {
    /// Whether claude.ai and ChatGPT can reach this address (main admin).
    ///
    /// `GET /services/mcp/check`
    pub async fn check_mcp_reachability(&self) -> NxResult<McpReachability> {
        self.send(
            Method::GET,
            &["services", "mcp", "check"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// The cached theme catalogue against this panel's themes directory.
    ///
    /// `GET /sub-themes/catalog`
    pub async fn get_sub_theme_catalog(&self) -> NxResult<SubThemeCatalog> {
        self.send(Method::GET, &["sub-themes", "catalog"], &Query::new(), None)
            .await?
            .decode()
    }

    /// Download the theme catalogue again (main admin).
    ///
    /// `POST /sub-themes/catalog/refresh`
    pub async fn refresh_sub_theme_catalog(&self) -> NxResult<SubThemeCatalog> {
        self.send(
            Method::POST,
            &["sub-themes", "catalog", "refresh"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Install or update a catalogue theme (main admin).
    ///
    /// `POST /sub-themes/catalog/{name}/install`
    pub async fn install_sub_theme(
        &self,
        name: &str,
        overwrite: Option<bool>,
    ) -> NxResult<SubThemeListing> {
        self.send(
            Method::POST,
            &["sub-themes", "catalog", name, "install"],
            &Query::new(),
            Some(json_body(&json!({ "overwrite": overwrite }))?),
        )
        .await?
        .decode()
    }

    /// Remove a theme the catalogue installed (main admin).
    ///
    /// `DELETE /sub-themes/catalog/{name}`
    pub async fn delete_sub_theme(&self, name: &str, discard_edits: Option<bool>) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["sub-themes", "catalog", name],
            &Query::new().opt("discardEdits", discard_edits),
            None,
        )
        .await
        .map(|_| ())
    }

    /// List settings (key/value).
    ///
    /// `GET /settings`
    pub async fn get_settings(&self, params: &ListParams) -> NxResult<Page<Setting>> {
        self.send(Method::GET, &["settings"], &params.query(), None)
            .await?
            .decode()
    }

    /// Create/update a setting.
    ///
    /// `PUT /settings/{key}`
    pub async fn update_setting(&self, key: &str, value: &str) -> NxResult<Setting> {
        self.send(
            Method::PUT,
            &["settings", key],
            &Query::new(),
            Some(json_body(&json!({ "value": value }))?),
        )
        .await?
        .decode()
    }

    /// Fetch the INCY deep-link key from INCY and store it.
    ///
    /// `POST /settings/incy-key/refresh`
    pub async fn refresh_incy_key(&self) -> NxResult<RefreshIncyKeyResult> {
        self.send(
            Method::POST,
            &["settings", "incy-key", "refresh"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Fetch the V2RayTun deep-link key from V2RayTun and store it.
    ///
    /// `POST /settings/v2raytun-key/refresh`
    pub async fn refresh_v2raytun_key(&self) -> NxResult<RefreshV2raytunKeyResult> {
        self.send(
            Method::POST,
            &["settings", "v2raytun-key", "refresh"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Subscription page themes installed on disk.
    ///
    /// `GET /sub-themes`
    pub async fn get_sub_themes(&self) -> NxResult<SubThemes> {
        self.send(Method::GET, &["sub-themes"], &Query::new(), None)
            .await?
            .decode()
    }

    /// The licence, this host's hardware id, usage against the caps, and the free tier.
    ///
    /// `GET /license`
    pub async fn get_license(&self) -> NxResult<LicenseView> {
        self.send(Method::GET, &["license"], &Query::new(), None)
            .await?
            .decode()
    }

    /// Install a licence token.
    ///
    /// `POST /license`
    pub async fn install_license(&self, token: &str) -> NxResult<LicenseView> {
        self.send(
            Method::POST,
            &["license"],
            &Query::new(),
            Some(json_body(&json!({ "token": token }))?),
        )
        .await?
        .decode()
    }

    /// Open a purchase with the licence service.
    ///
    /// `POST /license/checkout`
    pub async fn start_license_checkout(&self) -> NxResult<LicenseView> {
        self.send(Method::POST, &["license", "checkout"], &Query::new(), None)
            .await?
            .decode()
    }

    /// Check the licence with the licence service now.
    ///
    /// `POST /license/recheck`
    pub async fn recheck_license(&self) -> NxResult<LicenseView> {
        self.send(Method::POST, &["license", "recheck"], &Query::new(), None)
            .await?
            .decode()
    }

    /// Panel host + runtime metrics (the panel's own counterpart of /api/nodes/{id}/info).
    ///
    /// `GET /panel/info`
    pub async fn get_panel_info(&self) -> NxResult<PanelInfo> {
        self.send(Method::GET, &["panel", "info"], &Query::new(), None)
            .await?
            .decode()
    }

    /// The release check, the install method and the last (or running) upgrade (sudo only).
    ///
    /// `GET /panel/update`
    pub async fn get_panel_update(&self) -> NxResult<PanelUpdate> {
        self.send(Method::GET, &["panel", "update"], &Query::new(), None)
            .await?
            .decode()
    }

    /// Upgrade the panel to the newest release (sudo only).
    ///
    /// `POST /panel/update`
    pub async fn start_panel_update(&self) -> NxResult<PanelUpdate> {
        self.send(Method::POST, &["panel", "update"], &Query::new(), None)
            .await?
            .decode()
    }

    /// Ask the release stream now (sudo only).
    ///
    /// `POST /panel/update/check`
    pub async fn check_panel_update(&self) -> NxResult<PanelUpdate> {
        self.send(
            Method::POST,
            &["panel", "update", "check"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Download the newest node release into this panel's cache (sudo only).
    ///
    /// `POST /panel/update/node-cache`
    pub async fn refresh_node_cache(&self) -> NxResult<RefreshNodeCacheResult> {
        self.send(
            Method::POST,
            &["panel", "update", "node-cache"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Restart the panel (sudo only).
    ///
    /// `POST /restart`
    pub async fn restart_panel(&self) -> NxResult<RestartPanelResult> {
        self.send(Method::POST, &["restart"], &Query::new(), None)
            .await?
            .decode()
    }

    /// Generate an ECH keypair (server "ECH KEYS" PEM + client "ECH CONFIGS" PEM) for a public name.
    ///
    /// `POST /tools/ech-keypair`
    pub async fn generate_ech_keypair(
        &self,
        public_name: &str,
    ) -> NxResult<GenerateEchKeypairResult> {
        self.send(
            Method::POST,
            &["tools", "ech-keypair"],
            &Query::new(),
            Some(json_body(&json!({ "publicName": public_name }))?),
        )
        .await?
        .decode()
    }

    /// Render a link-name template against sample entries.
    ///
    /// `POST /tools/link-name-preview`
    pub async fn preview_link_names(
        &self,
        template: Option<&str>,
    ) -> NxResult<PreviewLinkNamesResult> {
        self.send(
            Method::POST,
            &["tools", "link-name-preview"],
            &Query::new(),
            Some(json_body(&json!({ "template": template }))?),
        )
        .await?
        .decode()
    }

    /// Generate a REALITY x25519 keypair and short id (or derive the public key of a supplied private key).
    ///
    /// `POST /tools/reality-keypair`
    pub async fn generate_reality_keypair(
        &self,
        private_key: Option<&str>,
    ) -> NxResult<RealityKeypair> {
        self.send(
            Method::POST,
            &["tools", "reality-keypair"],
            &Query::new(),
            Some(json_body(&json!({ "privateKey": private_key }))?),
        )
        .await?
        .decode()
    }

    /// Mint a VLESS Encryption server string (the inbound's `decryption`), or derive the client string of one.
    ///
    /// `POST /tools/vless-encryption`
    pub async fn generate_vless_encryption(
        &self,
        body: &GenerateVlessEncryptionRequest,
    ) -> NxResult<GenerateVlessEncryptionResult> {
        self.send(
            Method::POST,
            &["tools", "vless-encryption"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }
}

use super::*;

impl NxClient {
    /// The install options of the release installed on an addon's host (sudo; no token).
    ///
    /// `GET /addons/hosts/{slug}/settings`
    pub async fn get_addon_settings(&self, slug: &str) -> NxResult<AddonSettings> {
        self.send(
            Method::GET,
            &["addons", "hosts", slug, "settings"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Change an addon's install answers on its host (sudo; no token).
    ///
    /// `POST /addons/hosts/{slug}/settings`
    pub async fn change_addon_settings(
        &self,
        slug: &str,
        body: &ChangeAddonSettingsRequest,
    ) -> NxResult<AddonJob> {
        self.send(
            Method::POST,
            &["addons", "hosts", slug, "settings"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// The registered addons (sudo; no token) — a main admin holding every permission.
    ///
    /// `GET /addons`
    pub async fn get_addons(&self) -> NxResult<Vec<Addon>> {
        self.send(Method::GET, &["addons"], &Query::new(), None)
            .await?
            .decode_list()
    }

    /// Register the operator's own addon by hand (sudo; no token) — a main admin holding every permission.
    ///
    /// `POST /addons`
    pub async fn create_addon(&self, body: &AddonInput) -> NxResult<Addon> {
        self.send(
            Method::POST,
            &["addons"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Read and verify a signed addon's manifest (sudo; no token) — a main admin holding every permission.
    ///
    /// `POST /addons/preview`
    pub async fn preview_addon(&self, url: &str) -> NxResult<AddonConsent> {
        self.send(
            Method::POST,
            &["addons", "preview"],
            &Query::new(),
            Some(json_body(&json!({ "url": url }))?),
        )
        .await?
        .decode()
    }

    /// The addon directory as this panel last read it (sudo; no token) — a main admin holding every permission.
    ///
    /// `GET /addons/directory`
    pub async fn get_addon_directory(&self) -> NxResult<AddonDirectory> {
        self.send(Method::GET, &["addons", "directory"], &Query::new(), None)
            .await?
            .decode()
    }

    /// Read the addon directory now (sudo; no token) — a main admin holding every permission.
    ///
    /// `POST /addons/directory/check`
    pub async fn check_addon_directory(&self) -> NxResult<AddonDirectory> {
        self.send(
            Method::POST,
            &["addons", "directory", "check"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// How a listed addon is installed (sudo; no token) — a main admin holding every permission.
    ///
    /// `GET /addons/directory/{slug}`
    pub async fn get_addon_install_plan(&self, slug: &str) -> NxResult<AddonInstallPlan> {
        self.send(
            Method::GET,
            &["addons", "directory", slug],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Installs waiting for their addon to answer (sudo; no token) — a main admin holding every permission.
    ///
    /// `GET /addons/installs`
    pub async fn get_addon_installs(&self) -> NxResult<Vec<AddonInstall>> {
        self.send(Method::GET, &["addons", "installs"], &Query::new(), None)
            .await?
            .decode_list()
    }

    /// Start installing a listed addon by hand (sudo; no token) — a main admin holding every permission.
    ///
    /// `POST /addons/installs`
    pub async fn create_addon_install(
        &self,
        body: &CreateAddonInstallRequest,
    ) -> NxResult<AddonInstallCreated> {
        self.send(
            Method::POST,
            &["addons", "installs"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// An addon install, update or removal over SSH, and its log after cursor (sudo; no token).
    ///
    /// `GET /addons/jobs/{job}`
    pub async fn get_addon_job(&self, job_id: &str, cursor: Option<i64>) -> NxResult<AddonJobLog> {
        self.send(
            Method::GET,
            &["addons", "jobs", job_id],
            &Query::new().opt("cursor", cursor),
            None,
        )
        .await?
        .decode()
    }

    /// Stop a running addon job (sudo; no token) — what it already did on the host stays done.
    ///
    /// `POST /addons/jobs/{job}/cancel`
    pub async fn cancel_addon_job(&self, job_id: &str) -> NxResult<()> {
        self.send(
            Method::POST,
            &["addons", "jobs", job_id, "cancel"],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Hosts the panel installed an addon on over SSH (sudo; no token).
    ///
    /// `GET /addons/hosts`
    pub async fn get_addon_hosts(&self) -> NxResult<Vec<AddonHost>> {
        self.send(Method::GET, &["addons", "hosts"], &Query::new(), None)
            .await?
            .decode_list()
    }

    /// Update an addon on its host to the directory's latest release (sudo; no token).
    ///
    /// `POST /addons/hosts/{slug}/update`
    pub async fn update_addon_host(&self, slug: &str, body: &AddonSsh) -> NxResult<AddonJob> {
        self.send(
            Method::POST,
            &["addons", "hosts", slug, "update"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Remove an addon from its host (sudo; no token).
    ///
    /// `POST /addons/hosts/{slug}/uninstall`
    pub async fn uninstall_addon(
        &self,
        slug: &str,
        body: &UninstallAddonRequest,
    ) -> NxResult<AddonJob> {
        self.send(
            Method::POST,
            &["addons", "hosts", slug, "uninstall"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Cancel a waiting install (sudo; no token) — its claim code stops being honoured.
    ///
    /// `DELETE /addons/installs/{id}`
    pub async fn delete_addon_install(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["addons", "installs", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Whether the installed addon answers yet (sudo; no token) — a main admin holding every permission.
    ///
    /// `POST /addons/installs/{id}/check`
    pub async fn check_addon_install(&self, id: i64) -> NxResult<AddonInstallCheck> {
        self.send(
            Method::POST,
            &["addons", "installs", &id.to_string(), "check"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Register an installed addon with the code the panel issued (sudo; no token) — a main admin holding every permission.
    ///
    /// `POST /addons/installs/{id}/register`
    pub async fn register_addon_install(
        &self,
        id: i64,
        body: &RegisterAddonInstallRequest,
    ) -> NxResult<Addon> {
        self.send(
            Method::POST,
            &["addons", "installs", &id.to_string(), "register"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Register a signed addon by its claim code (sudo; no token) — a main admin holding every permission.
    ///
    /// `POST /addons/register`
    pub async fn register_addon(&self, body: &RegisterAddonRequest) -> NxResult<Addon> {
        self.send(
            Method::POST,
            &["addons", "register"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Edit the operator's own addon (sudo; no token) — a main admin holding every permission.
    ///
    /// `PUT /addons/{id}`
    pub async fn update_addon(&self, id: i64, body: &AddonInput) -> NxResult<Addon> {
        self.send(
            Method::PUT,
            &["addons", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Remove an addon (sudo; no token) — a main admin holding every permission.
    ///
    /// `DELETE /addons/{id}`
    pub async fn delete_addon(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["addons", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Set the link to an addon's interface (sudo; no token) — a main admin holding every permission.
    ///
    /// `PUT /addons/{id}/entry`
    pub async fn set_addon_entry(&self, id: i64, entry_url: &str) -> NxResult<Addon> {
        self.send(
            Method::PUT,
            &["addons", &id.to_string(), "entry"],
            &Query::new(),
            Some(json_body(&json!({ "entryUrl": entry_url }))?),
        )
        .await?
        .decode()
    }

    /// Choose the certificate an addon fetches from the panel (sudo; no token) — a main admin holding every permission.
    ///
    /// `PUT /addons/{id}/certificate`
    pub async fn set_addon_certificate(&self, id: i64, certificate_id: i64) -> NxResult<Addon> {
        self.send(
            Method::PUT,
            &["addons", &id.to_string(), "certificate"],
            &Query::new(),
            Some(json_body(&json!({ "certificateId": certificate_id }))?),
        )
        .await?
        .decode()
    }

    /// The certificate an addon serves, and whether the panel trusts it (sudo; no token) — a main admin holding every permission.
    ///
    /// `GET /addons/{id}/certificate/served`
    pub async fn get_addon_served_certificate(&self, id: i64) -> NxResult<AddonServedCertificate> {
        self.send(
            Method::GET,
            &["addons", &id.to_string(), "certificate", "served"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Trust the certificate an addon serves now (sudo; no token) — a main admin holding every permission.
    ///
    /// `PUT /addons/{id}/certificate/pin`
    pub async fn pin_addon_certificate(&self, id: i64, sha256: &str) -> NxResult<Addon> {
        self.send(
            Method::PUT,
            &["addons", &id.to_string(), "certificate", "pin"],
            &Query::new(),
            Some(json_body(&json!({ "sha256": sha256 }))?),
        )
        .await?
        .decode()
    }

    /// Suspend an addon (sudo; no token) — a main admin holding every permission.
    ///
    /// `POST /addons/{id}/suspend`
    pub async fn suspend_addon(&self, id: i64) -> NxResult<Addon> {
        self.send(
            Method::POST,
            &["addons", &id.to_string(), "suspend"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Resume a suspended addon (sudo; no token) — a main admin holding every permission.
    ///
    /// `POST /addons/{id}/resume`
    pub async fn resume_addon(&self, id: i64) -> NxResult<Addon> {
        self.send(
            Method::POST,
            &["addons", &id.to_string(), "resume"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Read a signed addon's manifest now (sudo; no token) — a main admin holding every permission.
    ///
    /// `POST /addons/{id}/check`
    pub async fn check_addon(&self, id: i64) -> NxResult<CheckAddonResult> {
        self.send(
            Method::POST,
            &["addons", &id.to_string(), "check"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Approve a signed addon's waiting update (sudo; no token) — a main admin holding every permission.
    ///
    /// `POST /addons/{id}/approve`
    pub async fn approve_addon(&self, id: i64, digest: &str) -> NxResult<Addon> {
        self.send(
            Method::POST,
            &["addons", &id.to_string(), "approve"],
            &Query::new(),
            Some(json_body(&json!({ "digest": digest }))?),
        )
        .await?
        .decode()
    }
}

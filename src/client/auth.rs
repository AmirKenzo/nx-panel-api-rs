use super::*;

impl NxClient {
    /// Complete the first-run setup.
    ///
    /// `POST /setup`
    pub async fn run_setup(&self, body: &SetupInput) -> NxResult<RunSetupResult> {
        self.send(
            Method::POST,
            &["setup"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Whether the first-run setup wizard should run.
    ///
    /// `GET /setup`
    pub async fn get_setup_state(&self, t: Option<&str>) -> NxResult<SetupState> {
        self.send(Method::GET, &["setup"], &Query::new().opt("t", t), None)
            .await?
            .decode()
    }

    /// Current admin session.
    ///
    /// `GET /me`
    pub async fn get_me(&self) -> NxResult<Me> {
        self.send(Method::GET, &["me"], &Query::new(), None)
            .await?
            .decode()
    }

    /// Change the current admin's password (any role).
    ///
    /// `PUT /me/password`
    pub async fn change_my_password(
        &self,
        current_password: &str,
        new_password: &str,
    ) -> NxResult<()> {
        self.send(
            Method::PUT,
            &["me", "password"],
            &Query::new(),
            Some(json_body(
                &json!({ "currentPassword": current_password, "newPassword": new_password }),
            )?),
        )
        .await
        .map(|_| ())
    }

    /// The caller's two-factor state.
    ///
    /// `GET /me/2fa`
    pub async fn get_my_2fa(&self) -> NxResult<TwoFactorState> {
        self.send(Method::GET, &["me", "2fa"], &Query::new(), None)
            .await?
            .decode()
    }

    /// Turn two-factor authentication off.
    ///
    /// `DELETE /me/2fa`
    pub async fn disable_my_2fa(&self, code: &str) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["me", "2fa"],
            &Query::new(),
            Some(json_body(&json!({ "code": code }))?),
        )
        .await
        .map(|_| ())
    }

    /// Start TOTP enrolment.
    ///
    /// `POST /me/2fa/totp`
    pub async fn start_my_totp(&self) -> NxResult<StartMyTotpResult> {
        self.send(Method::POST, &["me", "2fa", "totp"], &Query::new(), None)
            .await?
            .decode()
    }

    /// Finish TOTP enrolment.
    ///
    /// `POST /me/2fa/totp/confirm`
    pub async fn confirm_my_totp(&self, code: &str) -> NxResult<ConfirmTotpResult> {
        self.send(
            Method::POST,
            &["me", "2fa", "totp", "confirm"],
            &Query::new(),
            Some(json_body(&json!({ "code": code }))?),
        )
        .await?
        .decode()
    }

    /// Replace the recovery codes.
    ///
    /// `POST /me/2fa/recovery`
    pub async fn replace_my_recovery_codes(
        &self,
        code: &str,
    ) -> NxResult<ReplaceMyRecoveryCodesResult> {
        self.send(
            Method::POST,
            &["me", "2fa", "recovery"],
            &Query::new(),
            Some(json_body(&json!({ "code": code }))?),
        )
        .await?
        .decode()
    }

    /// Re-present the second factor on this session.
    ///
    /// `POST /me/confirm`
    pub async fn confirm_my_session(&self, code: &str) -> NxResult<ConfirmMySessionResult> {
        self.send(
            Method::POST,
            &["me", "confirm"],
            &Query::new(),
            Some(json_body(&json!({ "code": code }))?),
        )
        .await?
        .decode()
    }

    /// The caller's live login sessions.
    ///
    /// `GET /me/sessions`
    pub async fn get_my_sessions(&self) -> NxResult<Vec<AdminSession>> {
        self.send(Method::GET, &["me", "sessions"], &Query::new(), None)
            .await?
            .decode_list()
    }

    /// End every other session of the calling account.
    ///
    /// `DELETE /me/sessions`
    pub async fn delete_my_other_sessions(&self) -> NxResult<()> {
        self.send(Method::DELETE, &["me", "sessions"], &Query::new(), None)
            .await
            .map(|_| ())
    }

    /// End one of the caller's sessions.
    ///
    /// `DELETE /me/sessions/{id}`
    pub async fn delete_my_session(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["me", "sessions", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Save the calling admin's dashboard tile selection.
    ///
    /// `PUT /me/dashboard-tiles`
    pub async fn set_my_dashboard_tiles(&self, value: &str) -> NxResult<DashboardTiles> {
        self.send(
            Method::PUT,
            &["me", "dashboard-tiles"],
            &Query::new(),
            Some(json_body(&json!({ "value": value }))?),
        )
        .await?
        .decode()
    }

    /// The login page's single sign-on buttons (public).
    ///
    /// `GET /login/oidc`
    pub async fn get_oidc_buttons(&self) -> NxResult<OidcButtons> {
        self.send(Method::GET, &["login", "oidc"], &Query::new(), None)
            .await?
            .decode()
    }

    /// Start a sign-in at one provider (public).
    ///
    /// `POST /login/oidc/start`
    pub async fn start_oidc_login(&self, body: &StartOidcLoginRequest) -> NxResult<OidcRedirect> {
        self.send(
            Method::POST,
            &["login", "oidc", "start"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// The caller's own single sign-on links (session only).
    ///
    /// `GET /me/oidc`
    pub async fn get_my_oidc(&self) -> NxResult<MyOidc> {
        self.send(Method::GET, &["me", "oidc"], &Query::new(), None)
            .await?
            .decode()
    }

    /// Link an identity at the provider to the caller (session only).
    ///
    /// `POST /me/oidc/link`
    pub async fn link_my_oidc(
        &self,
        provider: i64,
        redirect_uri: &str,
        password: &str,
    ) -> NxResult<OidcRedirect> {
        self.send(
            Method::POST,
            &["me", "oidc", "link"],
            &Query::new(),
            Some(json_body(
                &json!({ "provider": provider, "redirectUri": redirect_uri, "password": password }),
            )?),
        )
        .await?
        .decode()
    }

    /// Unlink one of the caller's identities (session only).
    ///
    /// `DELETE /me/oidc/links/{id}`
    pub async fn unlink_my_oidc(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["me", "oidc", "links", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }
}

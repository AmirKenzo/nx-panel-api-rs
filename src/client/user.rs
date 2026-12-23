use super::*;

#[derive(serde::Deserialize)]
struct Links {
    #[serde(default, deserialize_with = "null_default")]
    links: Vec<String>,
}

impl NxClient {
    /// List users.
    ///
    /// `GET /users`
    pub async fn get_users(&self, params: &GetUsersParams) -> NxResult<Page<User>> {
        self.send(Method::GET, &["users"], &params.query(), None)
            .await?
            .decode()
    }

    /// Every user `params` selects, read in pages of 1000. `limit`, `offset`, `sort` and
    /// `order` are ignored.
    pub async fn get_all_users(&self, params: &GetUsersParams) -> NxResult<Vec<User>> {
        let mut params = GetUsersParams {
            limit: Some(MAX_PAGE_SIZE),
            offset: Some(0),
            sort: Some(UserSort::Id),
            order: Some(SortOrder::Asc),
            ..params.clone()
        };
        let mut users = Vec::new();
        loop {
            let page = self.get_users(&params).await?;
            let empty = page.items.is_empty();
            users.extend(page.items);
            if empty || users.len() as i64 >= page.total {
                return Ok(users);
            }
            params.offset = Some(users.len() as i64);
        }
    }

    /// Count users by status, plus the group labels in use. `admin_id` is an id, `0` or `me`.
    ///
    /// `GET /users/summary`
    pub async fn get_users_summary(&self, admin_id: Option<&str>) -> NxResult<UsersSummary> {
        let query = Query::new().opt("admin_id", admin_id);
        self.send(Method::GET, &["users", "summary"], &query, None)
            .await?
            .decode()
    }

    /// Read one user.
    ///
    /// `GET /users/{id}`
    pub async fn get_user(&self, id: i64) -> NxResult<User> {
        self.send(
            Method::GET,
            &["users", &id.to_string()],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Finds a user by its exact name. The panel only searches by substring, so prefer
    /// [`NxClient::get_user`] wherever the id is known.
    pub async fn find_user_by_name(&self, name: &str) -> NxResult<Option<User>> {
        let params = GetUsersParams {
            q: Some(name.to_owned()),
            ..GetUsersParams::default()
        };
        let users = self.get_all_users(&params).await?;
        Ok(users.into_iter().find(|user| user.name == name))
    }

    /// Create a user.
    ///
    /// `POST /users`
    pub async fn create_user(&self, user: &UserCreate) -> NxResult<User> {
        self.send(
            Method::POST,
            &["users"],
            &Query::new(),
            Some(json_body(user)?),
        )
        .await?
        .decode()
    }

    /// Create a batch of accounts.
    ///
    /// `POST /users/generate`
    pub async fn generate_users(&self, batch: &UsersGenerate) -> NxResult<GeneratedUsers> {
        self.send(
            Method::POST,
            &["users", "generate"],
            &Query::new(),
            Some(json_body(batch)?),
        )
        .await?
        .decode()
    }

    /// Change only the fields that are set.
    ///
    /// `PATCH /users/{id}`
    pub async fn patch_user(&self, id: i64, patch: &UserPatch) -> NxResult<User> {
        self.send(
            Method::PATCH,
            &["users", &id.to_string()],
            &Query::new(),
            Some(json_body(patch)?),
        )
        .await?
        .decode()
    }

    /// Replace a user. A field left unset is cleared, and an unset `enable` switches the user
    /// off, so prefer [`NxClient::patch_user`].
    ///
    /// `PUT /users/{id}`
    pub async fn replace_user(&self, id: i64, user: &UserCreate) -> NxResult<User> {
        self.send(
            Method::PUT,
            &["users", &id.to_string()],
            &Query::new(),
            Some(json_body(user)?),
        )
        .await?
        .decode()
    }

    /// Delete a user.
    ///
    /// `DELETE /users/{id}`
    pub async fn delete_user(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["users", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Add time or traffic to a user. A blind retry adds them twice; go through
    /// [`NxClient::idempotent`] to make it safe.
    ///
    /// `POST /users/renew/{id}`
    pub async fn renew_user(&self, id: i64, renewal: &UserRenewal) -> NxResult<User> {
        self.send(
            Method::POST,
            &["users", "renew", &id.to_string()],
            &Query::new(),
            Some(json_body(renewal)?),
        )
        .await?
        .decode()
    }

    /// Zero the current cycle's traffic; the lifetime totals stay.
    pub async fn reset_user_usage(&self, id: i64) -> NxResult<User> {
        let renewal = UserRenewal {
            reset_usage: Some(true),
            ..UserRenewal::default()
        };
        self.renew_user(id, &renewal).await
    }

    /// Run one operation on up to 5000 users. An empty id list is a no-op. A run that stopped
    /// part way still answers `Ok`, with [`BulkResult::error`] set.
    ///
    /// `POST /users/bulk/{op}`
    pub async fn bulk_users(&self, op: &BulkOp, users: &UserSelection) -> NxResult<BulkResult> {
        let mut body = op.body();
        let query = match users {
            UserSelection::Ids(ids) if ids.is_empty() => return Ok(BulkResult::default()),
            UserSelection::Ids(ids) => {
                body["ids"] = json!(ids);
                Query::new()
            }
            UserSelection::Filter(params) => params.filter(),
            UserSelection::All => Query::new().set("all", true),
        };
        self.send(
            Method::POST,
            &["users", "bulk", op.as_str()],
            &query,
            Some(json_body(&body)?),
        )
        .await?
        .decode()
    }

    /// Download users as a `csv` sheet or a `zip` of configs.
    ///
    /// `GET /users/export`
    pub async fn export_users(&self, format: &str, users: &UserSelection) -> NxResult<Vec<u8>> {
        let query = match users {
            UserSelection::Ids(ids) => {
                let ids: Vec<String> = ids.iter().map(i64::to_string).collect();
                Query::new().set("ids", ids.join(","))
            }
            UserSelection::Filter(params) => params.filter(),
            UserSelection::All => Query::new().set("all", true),
        };
        let query = query.set("format", format);
        self.send(Method::GET, &["users", "export"], &query, None)
            .await
            .map(|response| response.body)
    }

    /// The user's share links, one per config.
    ///
    /// `GET /users/{id}/links`
    pub async fn get_user_links(&self, id: i64) -> NxResult<Vec<String>> {
        let links: Links = self
            .send(
                Method::GET,
                &["users", &id.to_string(), "links"],
                &Query::new(),
                None,
            )
            .await?
            .decode()?;
        Ok(links.links)
    }

    /// Devices holding the user's subscription.
    ///
    /// `GET /users/{id}/devices`
    pub async fn get_user_devices(&self, id: i64) -> NxResult<UserDevices> {
        self.send(
            Method::GET,
            &["users", &id.to_string(), "devices"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Forget a device, which frees its place under the device limit.
    ///
    /// `DELETE /users/{id}/devices/{hwid}`
    pub async fn delete_user_device(&self, id: i64, hwid: &str) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["users", &id.to_string(), "devices", hwid],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// The user's live connections on one node.
    ///
    /// `GET /users/{id}/connections/{nodeId}`
    pub async fn get_user_sessions(
        &self,
        id: i64,
        node_id: i64,
        inbound: Option<&str>,
        outbound: Option<&str>,
    ) -> NxResult<UserSessions> {
        self.send(
            Method::GET,
            &[
                "users",
                &id.to_string(),
                "connections",
                &node_id.to_string(),
            ],
            &Query::new()
                .opt("inbound", inbound)
                .opt("outbound", outbound),
            None,
        )
        .await?
        .decode()
    }

    /// The user's traffic split across nodes, heaviest first.
    ///
    /// `GET /users/{id}/node-usage`
    pub async fn get_user_node_usage(
        &self,
        id: i64,
        window: Window,
        limit: Option<i64>,
    ) -> NxResult<UserNodeUsage> {
        self.send(
            Method::GET,
            &["users", &id.to_string(), "node-usage"],
            &window.query().opt("limit", limit),
            None,
        )
        .await?
        .decode()
    }

    /// The user's traffic over time. The panel keys this report by name, not by id.
    pub async fn get_user_stats(
        &self,
        name: &str,
        window: Window,
        node_id: Option<i64>,
    ) -> NxResult<StatsSeries> {
        self.get_stats("user", name, window, node_id).await
    }
}

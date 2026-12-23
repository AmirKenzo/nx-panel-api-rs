use super::*;

impl NxClient {
    /// The node's tailnets, per tailscale endpoint.
    ///
    /// `GET /nodes/{id}/tailnets`
    pub async fn get_node_tailnets(&self, id: i64) -> NxResult<NodeTailnets> {
        self.send(
            Method::GET,
            &["nodes", &id.to_string(), "tailnets"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Reality Check — the node's REALITY target candidates.
    ///
    /// `GET /nodes/{id}/reality-check`
    pub async fn get_reality_check(&self, id: i64) -> NxResult<RealityCheck> {
        self.send(
            Method::GET,
            &["nodes", &id.to_string(), "reality-check"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Scan for REALITY targets near the node.
    ///
    /// `POST /nodes/{id}/reality-check/scan`
    pub async fn scan_reality_targets(
        &self,
        id: i64,
        addresses: &[String],
    ) -> NxResult<RealityCheck> {
        self.send(
            Method::POST,
            &["nodes", &id.to_string(), "reality-check", "scan"],
            &Query::new(),
            Some(json_body(&json!({ "addresses": addresses }))?),
        )
        .await?
        .decode()
    }

    /// Add the operator's own names to the node's Reality Check.
    ///
    /// `POST /nodes/{id}/reality-check/names`
    pub async fn add_reality_names(&self, id: i64, names: &[String]) -> NxResult<RealityCheck> {
        self.send(
            Method::POST,
            &["nodes", &id.to_string(), "reality-check", "names"],
            &Query::new(),
            Some(json_body(&json!({ "names": names }))?),
        )
        .await?
        .decode()
    }

    /// Set the test-list or Host-pool mark on many sites at once.
    ///
    /// `PATCH /nodes/{id}/reality-check/sites`
    pub async fn update_reality_sites(
        &self,
        id: i64,
        body: &UpdateRealitySitesRequest,
    ) -> NxResult<RealityCheck> {
        self.send(
            Method::PATCH,
            &["nodes", &id.to_string(), "reality-check", "sites"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// List a site for the test, or put it in the node's Host pool.
    ///
    /// `PATCH /nodes/{id}/reality-check/sites/{site}`
    pub async fn update_reality_site(
        &self,
        id: i64,
        site: i64,
        body: &UpdateRealitySiteRequest,
    ) -> NxResult<RealityCheck> {
        self.send(
            Method::PATCH,
            &[
                "nodes",
                &id.to_string(),
                "reality-check",
                "sites",
                &site.to_string(),
            ],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Remove a site from the node's Reality Check.
    ///
    /// `DELETE /nodes/{id}/reality-check/sites/{site}`
    pub async fn delete_reality_site(&self, id: i64, site: i64) -> NxResult<RealityCheck> {
        self.send(
            Method::DELETE,
            &[
                "nodes",
                &id.to_string(),
                "reality-check",
                "sites",
                &site.to_string(),
            ],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Test the listed sites from the other nodes.
    ///
    /// `POST /nodes/{id}/reality-check/test`
    pub async fn test_reality_sites(
        &self,
        id: i64,
        body: &TestRealitySitesRequest,
    ) -> NxResult<RealityRun> {
        self.send(
            Method::POST,
            &["nodes", &id.to_string(), "reality-check", "test"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Set the node's own REALITY target.
    ///
    /// `PUT /nodes/{id}/reality-check/target`
    pub async fn set_reality_target(
        &self,
        id: i64,
        body: &SetRealityTargetRequest,
    ) -> NxResult<RealityTarget> {
        self.send(
            Method::PUT,
            &["nodes", &id.to_string(), "reality-check", "target"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Clear the node's own REALITY target.
    ///
    /// `DELETE /nodes/{id}/reality-check/target`
    pub async fn clear_reality_target(&self, id: i64) -> NxResult<RealityTarget> {
        self.send(
            Method::DELETE,
            &["nodes", &id.to_string(), "reality-check", "target"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// List nodes.
    ///
    /// `GET /nodes`
    pub async fn get_nodes(&self, params: &ListParams) -> NxResult<Page<Node>> {
        self.send(Method::GET, &["nodes"], &params.query(), None)
            .await?
            .decode()
    }

    /// Create a node.
    ///
    /// `POST /nodes`
    pub async fn create_node(&self, body: &NodeInput) -> NxResult<Node> {
        self.send(
            Method::POST,
            &["nodes"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Update a node.
    ///
    /// `PUT /nodes/{id}`
    ///
    /// Replaces the whole row: start from `NodeInput::from` of the current one.
    pub async fn update_node(&self, id: i64, body: &NodeInput) -> NxResult<Node> {
        self.send(
            Method::PUT,
            &["nodes", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Delete a node.
    ///
    /// `DELETE /nodes/{id}`
    pub async fn delete_node(&self, id: i64) -> NxResult<DeleteNodeResult> {
        self.send(
            Method::DELETE,
            &["nodes", &id.to_string()],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Push the full config to the node.
    ///
    /// `POST /nodes/{id}/sync`
    pub async fn sync_node(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::POST,
            &["nodes", &id.to_string(), "sync"],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Re-establish the mTLS connection.
    ///
    /// `POST /nodes/{id}/reconnect`
    pub async fn reconnect_node(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::POST,
            &["nodes", &id.to_string(), "reconnect"],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Re-pin the node server certificate.
    ///
    /// `POST /nodes/{id}/repin`
    pub async fn repin_node(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::POST,
            &["nodes", &id.to_string(), "repin"],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Enable/disable a node.
    ///
    /// `POST /nodes/{id}/enabled`
    pub async fn set_node_enabled(&self, id: i64, enabled: bool) -> NxResult<()> {
        self.send(
            Method::POST,
            &["nodes", &id.to_string(), "enabled"],
            &Query::new(),
            Some(json_body(&json!({ "enabled": enabled }))?),
        )
        .await
        .map(|_| ())
    }

    /// Assign an outbound/route template to a node.
    ///
    /// `PUT /nodes/{id}/template`
    pub async fn set_node_template(&self, id: i64, template_id: Option<i64>) -> NxResult<()> {
        self.send(
            Method::PUT,
            &["nodes", &id.to_string(), "template"],
            &Query::new(),
            Some(json_body(&json!({ "templateId": template_id }))?),
        )
        .await
        .map(|_| ())
    }

    /// Point a node at a different server.
    ///
    /// `POST /nodes/{id}/move`
    pub async fn move_node(&self, id: i64, body: &MoveNodeRequest) -> NxResult<Node> {
        self.send(
            Method::POST,
            &["nodes", &id.to_string(), "move"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Remove the panel's SSH key from the node's server.
    ///
    /// `POST /nodes/{id}/ssh/revoke`
    pub async fn revoke_node_ssh_key(
        &self,
        id: i64,
        body: &SshCredentials,
    ) -> NxResult<RevokeNodeSshKeyResult> {
        self.send(
            Method::POST,
            &["nodes", &id.to_string(), "ssh", "revoke"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Node binaries this panel has staged, and their versions.
    ///
    /// `GET /nodes/install/versions`
    pub async fn get_node_install_versions(&self) -> NxResult<NodeInstallVersions> {
        self.send(
            Method::GET,
            &["nodes", "install", "versions"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Inspect a node's host over SSH and report the install plan.
    ///
    /// `POST /nodes/{id}/install/probe`
    pub async fn probe_node_host(&self, id: i64, body: &SshCredentials) -> NxResult<ProbeResult> {
        self.send(
            Method::POST,
            &["nodes", &id.to_string(), "install", "probe"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Install, update or remove the node on its server over SSH.
    ///
    /// `POST /nodes/{id}/install`
    pub async fn install_node(&self, id: i64, body: &InstallRequest) -> NxResult<InstallJob> {
        self.send(
            Method::POST,
            &["nodes", &id.to_string(), "install"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Poll an install job's state and output.
    ///
    /// `GET /nodes/install/jobs/{job}`
    pub async fn get_node_install_job(
        &self,
        job_id: &str,
        cursor: Option<i64>,
    ) -> NxResult<NodeInstallJobLog> {
        self.send(
            Method::GET,
            &["nodes", "install", "jobs", job_id],
            &Query::new().opt("cursor", cursor),
            None,
        )
        .await?
        .decode()
    }

    /// Abort a running install.
    ///
    /// `POST /nodes/install/jobs/{job}/cancel`
    pub async fn cancel_node_install_job(&self, job_id: &str) -> NxResult<()> {
        self.send(
            Method::POST,
            &["nodes", "install", "jobs", job_id, "cancel"],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Per-user traffic on a node over a window.
    ///
    /// `GET /nodes/{id}/stats`
    pub async fn get_node_stats(&self, id: i64, window: Window) -> NxResult<NodeUsage> {
        self.send(
            Method::GET,
            &["nodes", &id.to_string(), "stats"],
            &window.query(),
            None,
        )
        .await?
        .decode()
    }

    /// A node's disk, memory and load over a window, with its uptime bar.
    ///
    /// `GET /nodes/{id}/health`
    pub async fn get_node_health(&self, id: i64, window: Window) -> NxResult<NodeHealth> {
        self.send(
            Method::GET,
            &["nodes", &id.to_string(), "health"],
            &window.query(),
            None,
        )
        .await?
        .decode()
    }

    /// Tail the node engine logs.
    ///
    /// `GET /nodes/{id}/logs`
    pub async fn get_node_logs(&self, id: i64, since: Option<i64>) -> NxResult<NodeLogs> {
        self.send(
            Method::GET,
            &["nodes", &id.to_string(), "logs"],
            &Query::new().opt("since", since),
            None,
        )
        .await?
        .decode()
    }

    /// Node host + runtime metrics (cpu/mem/uptime).
    ///
    /// `GET /nodes/{id}/info`
    pub async fn get_node_info(&self, id: i64) -> NxResult<ServerInfo> {
        self.send(
            Method::GET,
            &["nodes", &id.to_string(), "info"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Set the node engine log level live (no restart).
    ///
    /// `POST /nodes/{id}/log-level`
    pub async fn set_node_log_level(&self, id: i64, level: &str) -> NxResult<()> {
        self.send(
            Method::POST,
            &["nodes", &id.to_string(), "log-level"],
            &Query::new(),
            Some(json_body(&json!({ "level": level }))?),
        )
        .await
        .map(|_| ())
    }

    /// Live connections on this node, per user and inbound.
    ///
    /// `GET /nodes/{id}/connections`
    pub async fn get_node_connections(&self, id: i64) -> NxResult<NodeConnections> {
        self.send(
            Method::GET,
            &["nodes", &id.to_string(), "connections"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Drop one user's live connections on this node.
    ///
    /// `POST /nodes/{id}/connections/close`
    pub async fn close_node_connections(
        &self,
        id: i64,
        body: &CloseNodeConnectionsRequest,
    ) -> NxResult<CloseConnsResult> {
        self.send(
            Method::POST,
            &["nodes", &id.to_string(), "connections", "close"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// The outbounds and endpoints a check can run on.
    ///
    /// `GET /nodes/{id}/check-outbound`
    pub async fn get_checkable_outbounds(&self, id: i64) -> NxResult<Vec<CheckOutboundRow>> {
        self.send(
            Method::GET,
            &["nodes", &id.to_string(), "check-outbound"],
            &Query::new(),
            None,
        )
        .await?
        .decode_list()
    }

    /// URL-test an outbound/endpoint by tag (latency check).
    ///
    /// `POST /nodes/{id}/check-outbound`
    pub async fn check_node_outbound(
        &self,
        id: i64,
        tag: &str,
        link: Option<&str>,
    ) -> NxResult<OutboundCheckResult> {
        self.send(
            Method::POST,
            &["nodes", &id.to_string(), "check-outbound"],
            &Query::new().set("tag", tag).opt("link", link),
            None,
        )
        .await?
        .decode()
    }

    /// The inbounds a route test can start from on this node.
    ///
    /// `GET /nodes/{id}/route-test`
    pub async fn get_route_test_form(&self, id: i64) -> NxResult<RouteTestForm> {
        self.send(
            Method::GET,
            &["nodes", &id.to_string(), "route-test"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// How the node would route a described connection.
    ///
    /// `POST /nodes/{id}/route-test`
    pub async fn test_route(&self, id: i64, body: &RouteTestRequest) -> NxResult<RouteTestResult> {
        self.send(
            Method::POST,
            &["nodes", &id.to_string(), "route-test"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// The route test, then one real connection down the path it found.
    ///
    /// `POST /nodes/{id}/route-test/dial`
    pub async fn test_route_dial(
        &self,
        id: i64,
        body: &RouteTestRequest,
    ) -> NxResult<RouteTestResult> {
        self.send(
            Method::POST,
            &["nodes", &id.to_string(), "route-test", "dial"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Which of the node's loaded rule sets an address falls in.
    ///
    /// `POST /nodes/{id}/ruleset-test`
    pub async fn test_rule_sets(
        &self,
        id: i64,
        body: &RuleSetTestRequest,
    ) -> NxResult<RuleSetTestResult> {
        self.send(
            Method::POST,
            &["nodes", &id.to_string(), "ruleset-test"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Heaviest users across the fleet over a window.
    ///
    /// `GET /reports/top-users`
    pub async fn get_top_users(&self, window: Window, limit: Option<i64>) -> NxResult<TopUsers> {
        self.send(
            Method::GET,
            &["reports", "top-users"],
            &window.query().opt("limit", limit),
            None,
        )
        .await?
        .decode()
    }

    /// Traffic per node over a window.
    ///
    /// `GET /reports/node-usage`
    pub async fn get_node_totals(
        &self,
        window: Window,
        limit: Option<i64>,
    ) -> NxResult<NodeTotals> {
        self.send(
            Method::GET,
            &["reports", "node-usage"],
            &window.query().opt("limit", limit),
            None,
        )
        .await?
        .decode()
    }
}

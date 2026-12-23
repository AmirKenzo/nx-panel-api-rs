use super::*;

impl NxClient {
    /// Every node's addresses for tunnels.
    ///
    /// `GET /tunnels/node-hosts`
    pub async fn get_tunnel_node_hosts(&self) -> NxResult<Vec<TunnelNodeHosts>> {
        self.send(Method::GET, &["tunnels", "node-hosts"], &Query::new(), None)
            .await?
            .decode_list()
    }

    /// Set a node's addresses for tunnels.
    ///
    /// `PUT /tunnels/node-hosts/{id}`
    pub async fn set_tunnel_node_hosts(
        &self,
        id: i64,
        hosts: &[String],
    ) -> NxResult<TunnelNodeHosts> {
        self.send(
            Method::PUT,
            &["tunnels", "node-hosts", &id.to_string()],
            &Query::new(),
            Some(json_body(&json!({ "hosts": hosts }))?),
        )
        .await?
        .decode()
    }

    /// Return a node to its link addresses for tunnels.
    ///
    /// `DELETE /tunnels/node-hosts/{id}`
    pub async fn reset_tunnel_node_hosts(&self, id: i64) -> NxResult<ResetTunnelNodeHostsResult> {
        self.send(
            Method::DELETE,
            &["tunnels", "node-hosts", &id.to_string()],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// List tunnels.
    ///
    /// `GET /tunnels`
    pub async fn get_tunnels(&self, params: &ListParams) -> NxResult<Page<Tunnel>> {
        self.send(Method::GET, &["tunnels"], &params.query(), None)
            .await?
            .decode()
    }

    /// Create a tunnel.
    ///
    /// `POST /tunnels`
    pub async fn create_tunnel(&self, body: &TunnelInput) -> NxResult<Tunnel> {
        self.send(
            Method::POST,
            &["tunnels"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Update a tunnel.
    ///
    /// `PUT /tunnels/{id}`
    ///
    /// Replaces the whole row: start from `TunnelInput::from` of the current one.
    pub async fn update_tunnel(&self, id: i64, body: &TunnelInput) -> NxResult<Tunnel> {
        self.send(
            Method::PUT,
            &["tunnels", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Delete a tunnel.
    ///
    /// `DELETE /tunnels/{id}`
    pub async fn delete_tunnel(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["tunnels", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Live tunnel health.
    ///
    /// `GET /tunnels/{id}/status`
    pub async fn get_tunnel_status(&self, id: i64) -> NxResult<TunnelStatus> {
        self.send(
            Method::GET,
            &["tunnels", &id.to_string(), "status"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Rebuild both halves of a tunnel live.
    ///
    /// `POST /tunnels/{id}/reset`
    pub async fn reset_tunnel(&self, id: i64) -> NxResult<TunnelReset> {
        self.send(
            Method::POST,
            &["tunnels", &id.to_string(), "reset"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// Duplicate a tunnel onto another relay.
    ///
    /// `POST /tunnels/{id}/duplicate`
    pub async fn duplicate_tunnel(
        &self,
        id: i64,
        body: &DuplicateTunnelRequest,
    ) -> NxResult<Tunnel> {
        self.send(
            Method::POST,
            &["tunnels", &id.to_string(), "duplicate"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// One operation over several tunnels.
    ///
    /// `POST /tunnels/bulk`
    pub async fn bulk_tunnels(&self, body: &BulkTunnelsRequest) -> NxResult<TunnelBulkResult> {
        self.send(
            Method::POST,
            &["tunnels", "bulk"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }
}

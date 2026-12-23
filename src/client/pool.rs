use super::*;

impl NxClient {
    /// Convert pasted share links into outbounds (preview).
    ///
    /// `POST /outbounds/import`
    pub async fn preview_outbound_import(&self, text: &str) -> NxResult<ImportPreview> {
        self.send(
            Method::POST,
            &["outbounds", "import"],
            &Query::new(),
            Some(json_body(&json!({ "text": text }))?),
        )
        .await?
        .decode()
    }

    /// Convert a VPN client file into an endpoint (preview).
    ///
    /// `POST /endpoints/import/file`
    pub async fn preview_endpoint_import(
        &self,
        body: &PreviewEndpointImportRequest,
    ) -> NxResult<ImportPreview> {
        self.send(
            Method::POST,
            &["endpoints", "import", "file"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// NordVPN's countries with WireGuard servers.
    ///
    /// `GET /endpoints/import/nord/countries`
    pub async fn get_nord_countries(&self) -> NxResult<Vec<NordCountry>> {
        self.send(
            Method::GET,
            &["endpoints", "import", "nord", "countries"],
            &Query::new(),
            None,
        )
        .await?
        .decode_list()
    }

    /// A NordVPN country's WireGuard servers, least loaded first.
    ///
    /// `GET /endpoints/import/nord/servers`
    pub async fn get_nord_servers(&self, country: i64) -> NxResult<Vec<NordServer>> {
        self.send(
            Method::GET,
            &["endpoints", "import", "nord", "servers"],
            &Query::new().set("country", country),
            None,
        )
        .await?
        .decode_list()
    }

    /// Build WireGuard endpoints for chosen NordVPN servers (preview).
    ///
    /// `POST /endpoints/import/nord`
    pub async fn preview_nord_import(
        &self,
        body: &PreviewNordImportRequest,
    ) -> NxResult<ImportPreview> {
        self.send(
            Method::POST,
            &["endpoints", "import", "nord"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// PIA's regions and WireGuard servers, from its signed server list.
    ///
    /// `GET /endpoints/import/pia/regions`
    pub async fn get_pia_regions(&self) -> NxResult<Vec<PiaRegion>> {
        self.send(
            Method::GET,
            &["endpoints", "import", "pia", "regions"],
            &Query::new(),
            None,
        )
        .await?
        .decode_list()
    }

    /// Register a WireGuard key with chosen PIA servers (preview).
    ///
    /// `POST /endpoints/import/pia`
    pub async fn preview_pia_import(
        &self,
        body: &PreviewPiaImportRequest,
    ) -> NxResult<ImportPreview> {
        self.send(
            Method::POST,
            &["endpoints", "import", "pia"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// List plans.
    ///
    /// `GET /plans`
    pub async fn get_plans(&self, params: &ListParams) -> NxResult<Page<Plan>> {
        self.send(Method::GET, &["plans"], &params.query(), None)
            .await?
            .decode()
    }

    /// Create a plan.
    ///
    /// `POST /plans`
    pub async fn create_plan(&self, body: &PlanInput) -> NxResult<Plan> {
        self.send(
            Method::POST,
            &["plans"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Update a plan.
    ///
    /// `PUT /plans/{id}`
    ///
    /// Replaces the whole row: start from `PlanInput::from` of the current one.
    pub async fn update_plan(&self, id: i64, body: &PlanInput) -> NxResult<Plan> {
        self.send(
            Method::PUT,
            &["plans", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Delete a plan.
    ///
    /// `DELETE /plans/{id}`
    pub async fn delete_plan(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["plans", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// List templates.
    ///
    /// `GET /templates`
    pub async fn get_templates(&self, params: &ListParams) -> NxResult<Page<Template>> {
        self.send(Method::GET, &["templates"], &params.query(), None)
            .await?
            .decode()
    }

    /// Create a template.
    ///
    /// `POST /templates`
    ///
    /// The answer leaves out the selected rows (`inbounds` and the like are empty): read the
    /// template again before building an update from it.
    pub async fn create_template(&self, body: &TemplateInput) -> NxResult<Template> {
        self.send(
            Method::POST,
            &["templates"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Update a template.
    ///
    /// `PUT /templates/{id}`
    ///
    /// Replaces the whole row: start from `TemplateInput::from` of the current one.
    pub async fn update_template(&self, id: i64, body: &TemplateInput) -> NxResult<Template> {
        self.send(
            Method::PUT,
            &["templates", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Delete a template.
    ///
    /// `DELETE /templates/{id}`
    pub async fn delete_template(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["templates", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// List inbounds.
    ///
    /// `GET /inbounds`
    pub async fn get_inbounds(&self, params: &ListParams) -> NxResult<Page<Inbound>> {
        self.send(Method::GET, &["inbounds"], &params.query(), None)
            .await?
            .decode()
    }

    /// Create an inbound.
    ///
    /// `POST /inbounds`
    pub async fn create_inbound(&self, body: &InboundInput) -> NxResult<Inbound> {
        self.send(
            Method::POST,
            &["inbounds"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Update an inbound.
    ///
    /// `PUT /inbounds/{id}`
    ///
    /// Replaces the whole row: start from `InboundInput::from` of the current one.
    pub async fn update_inbound(&self, id: i64, body: &InboundInput) -> NxResult<Inbound> {
        self.send(
            Method::PUT,
            &["inbounds", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Delete an inbound.
    ///
    /// `DELETE /inbounds/{id}`
    pub async fn delete_inbound(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["inbounds", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Set which domain fronts are enabled on this inbound.
    ///
    /// `PUT /inbounds/{id}/fronts`
    pub async fn set_inbound_fronts(
        &self,
        id: i64,
        front_ids: &[i64],
    ) -> NxResult<Vec<DomainFront>> {
        self.send(
            Method::PUT,
            &["inbounds", &id.to_string(), "fronts"],
            &Query::new(),
            Some(json_body(&json!({ "frontIds": front_ids }))?),
        )
        .await?
        .decode_list()
    }

    /// List pool outbounds (selectable by templates).
    ///
    /// `GET /outbounds`
    pub async fn get_outbounds(&self, params: &ListParams) -> NxResult<Page<Outbound>> {
        self.send(Method::GET, &["outbounds"], &params.query(), None)
            .await?
            .decode()
    }

    /// Create a pool outbound.
    ///
    /// `POST /outbounds`
    pub async fn create_outbound(&self, body: &OutboundInput) -> NxResult<Outbound> {
        self.send(
            Method::POST,
            &["outbounds"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Update a pool outbound.
    ///
    /// `PUT /outbounds/{id}`
    ///
    /// Replaces the whole row: start from `OutboundInput::from` of the current one.
    pub async fn update_outbound(&self, id: i64, body: &OutboundInput) -> NxResult<Outbound> {
        self.send(
            Method::PUT,
            &["outbounds", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Delete a pool outbound.
    ///
    /// `DELETE /outbounds/{id}`
    pub async fn delete_outbound(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["outbounds", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// List pool endpoints (selectable by templates).
    ///
    /// `GET /endpoints`
    pub async fn get_endpoints(&self, params: &ListParams) -> NxResult<Page<Endpoint>> {
        self.send(Method::GET, &["endpoints"], &params.query(), None)
            .await?
            .decode()
    }

    /// Create a pool endpoint.
    ///
    /// `POST /endpoints`
    pub async fn create_endpoint(&self, body: &EndpointInput) -> NxResult<Endpoint> {
        self.send(
            Method::POST,
            &["endpoints"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Update a pool endpoint.
    ///
    /// `PUT /endpoints/{id}`
    ///
    /// Replaces the whole row: start from `EndpointInput::from` of the current one.
    pub async fn update_endpoint(&self, id: i64, body: &EndpointInput) -> NxResult<Endpoint> {
        self.send(
            Method::PUT,
            &["endpoints", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Delete a pool endpoint.
    ///
    /// `DELETE /endpoints/{id}`
    pub async fn delete_endpoint(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["endpoints", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// The preset catalogue.
    ///
    /// `GET /presets`
    pub async fn get_presets(&self) -> NxResult<PresetCatalogue> {
        self.send(Method::GET, &["presets"], &Query::new(), None)
            .await?
            .decode()
    }

    /// List rule sets (remote lists the panel mirrors, selectable by templates).
    ///
    /// `GET /rule-sets`
    pub async fn get_rule_sets(&self, params: &ListParams) -> NxResult<Page<RuleSet>> {
        self.send(Method::GET, &["rule-sets"], &params.query(), None)
            .await?
            .decode()
    }

    /// Create a rule set.
    ///
    /// `POST /rule-sets`
    pub async fn create_rule_set(&self, body: &RuleSetInput) -> NxResult<RuleSet> {
        self.send(
            Method::POST,
            &["rule-sets"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Update a rule set.
    ///
    /// `PUT /rule-sets/{id}`
    ///
    /// Replaces the whole row: start from `RuleSetInput::from` of the current one.
    pub async fn update_rule_set(&self, id: i64, body: &RuleSetInput) -> NxResult<RuleSet> {
        self.send(
            Method::PUT,
            &["rule-sets", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Delete a rule set.
    ///
    /// `DELETE /rule-sets/{id}`
    pub async fn delete_rule_set(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["rule-sets", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Re-download a rule set from its upstream now.
    ///
    /// `POST /rule-sets/{id}/refresh`
    pub async fn refresh_rule_set(&self, id: i64) -> NxResult<RuleSet> {
        self.send(
            Method::POST,
            &["rule-sets", &id.to_string(), "refresh"],
            &Query::new(),
            None,
        )
        .await?
        .decode()
    }

    /// The domain-front catalogue.
    ///
    /// `GET /fronts`
    pub async fn get_fronts(&self, params: &ListParams) -> NxResult<Page<DomainFront>> {
        self.send(Method::GET, &["fronts"], &params.query(), None)
            .await?
            .decode()
    }

    /// Add a domain front.
    ///
    /// `POST /fronts`
    pub async fn create_front(&self, body: &DomainFrontInput) -> NxResult<DomainFront> {
        self.send(
            Method::POST,
            &["fronts"],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Edit a domain front.
    ///
    /// `PUT /fronts/{id}`
    pub async fn update_front(&self, id: i64, body: &DomainFrontInput) -> NxResult<DomainFront> {
        self.send(
            Method::PUT,
            &["fronts", &id.to_string()],
            &Query::new(),
            Some(json_body(body)?),
        )
        .await?
        .decode()
    }

    /// Remove a domain front.
    ///
    /// `DELETE /fronts/{id}`
    pub async fn delete_front(&self, id: i64) -> NxResult<()> {
        self.send(
            Method::DELETE,
            &["fronts", &id.to_string()],
            &Query::new(),
            None,
        )
        .await
        .map(|_| ())
    }
}

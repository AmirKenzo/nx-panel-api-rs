//! Runs against a real test panel named in `.env` (or the environment):
//!
//! ```text
//! NX_PANEL_URL=https://panel.example.com:28431/secret-path
//! NX_PANEL_TOKEN=...
//! NX_PANEL_VERIFY=false
//! ```
//!
//! `cargo test --test live -- --ignored --nocapture`
//!
//! Everything it creates is named `sdk-test-*` and deleted again.

use std::time::{SystemTime, UNIX_EPOCH};

use nx_panel_api::client::{BackupContents, GetChangesParams, GetUsersParams, ListParams};
use nx_panel_api::client::{UserSelection, Window};
use nx_panel_api::models::*;
use nx_panel_api::{HttpOptions, NxClient, NxError, NxResult, build_http_client_with};
use serde_json::json;

const DAY: i64 = 86400;

fn setting(name: &str) -> Option<String> {
    std::env::var(name).ok().or_else(|| {
        let file = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/.env")).ok()?;
        file.lines()
            .filter_map(|line| line.split_once('='))
            .find(|(key, _)| key.trim() == name)
            .map(|(_, value)| value.trim().trim_matches('"').to_owned())
    })
}

fn anonymous() -> NxClient {
    let options = HttpOptions {
        verify: setting("NX_PANEL_VERIFY").as_deref() != Some("false"),
        timeout: std::time::Duration::from_secs(30),
        ..HttpOptions::default()
    };
    let url = setting("NX_PANEL_URL").expect("NX_PANEL_URL is not set");
    NxClient::anonymous(build_http_client_with(&options).unwrap(), &url).unwrap()
}

fn panel() -> NxClient {
    anonymous().with_token(setting("NX_PANEL_TOKEN").expect("NX_PANEL_TOKEN is not set"))
}

fn now() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    since.as_secs() as i64
}

/// Prints the outcome. Only an answer the crate cannot read is a failure here: a refusal may
/// come from the token's scopes or the panel's setup.
fn check<T>(failures: &mut Vec<String>, name: &str, result: NxResult<T>) {
    match result {
        Ok(_) => println!("ok       {name}"),
        Err(NxError::Status(err)) => println!("refused  {name}: {err}"),
        Err(err) => {
            println!("FAILED   {name}: {err}");
            failures.push(name.to_owned());
        }
    }
}

macro_rules! sweep {
    ($failures:ident, $panel:ident, $($method:ident($($arg:expr),*)),+ $(,)?) => {
        $(check(&mut $failures, stringify!($method), $panel.$method($($arg),*).await);)+
    };
}

#[tokio::test]
#[ignore = "needs a real panel"]
async fn public_routes() {
    let panel = anonymous();
    let mut failures = Vec::new();
    sweep!(
        failures,
        panel,
        get_setup_state(None),
        get_oidc_buttons(),
        get_branding(),
        get_openapi(),
        get_openapi_yaml(),
        get_node_install_script(),
    );
    assert!(failures.is_empty(), "{failures:?}");
    assert!(panel.get_me().await.unwrap_err().is_unauthorized());
    let wrong = panel.with_token("wrong").get_me().await;
    assert!(wrong.unwrap_err().is_unauthorized());
}

#[tokio::test]
#[ignore = "needs a real panel"]
async fn every_read_decodes() {
    let panel = panel();
    let list = &ListParams::default();
    let mut failures = Vec::new();
    sweep!(
        failures,
        panel,
        get_me(),
        get_my_2fa(),
        get_my_sessions(),
        get_my_oidc(),
        get_my_telegram(),
        get_my_telegram_events(None),
        get_my_email(),
        get_my_email_events(None),
        get_my_oauth_grants(),
        get_oauth_grants(None),
        get_admin_sub_domains(None),
        get_roles(list),
        get_admins(list),
        get_scopes(),
        get_tokens(list),
        get_changes(&GetChangesParams::default()),
        get_change_facets(),
        get_bans(),
        get_addons(),
        get_addon_directory(),
        get_addon_installs(),
        get_addon_hosts(),
        get_backups(),
        get_backup_schedule(),
        download_backup(BackupContents::default(), Some("sdk-test")),
        get_certificates(list),
        get_mtls_certificate(),
        get_ingress(),
        get_ingress_revisions(),
        get_brandings(),
        get_metrics(),
        get_nodes(list),
        get_node_install_versions(),
        get_top_users(Window::Hours(24), None),
        get_node_totals(Window::Hours(24), None),
        get_plans(list),
        get_templates(list),
        get_inbounds(list),
        get_outbounds(list),
        get_endpoints(list),
        get_presets(),
        get_rule_sets(list),
        get_fronts(list),
        get_services(),
        get_telegram_events(None, None),
        get_telegram_chats(),
        get_email_events(None, None),
        get_email_recipients(),
        get_oidc_presets(),
        get_oidc_providers(),
        get_oidc_links(),
        check_mcp_reachability(),
        get_sub_theme_catalog(),
        get_sub_themes(),
        get_settings(list),
        get_license(),
        get_panel_info(),
        get_panel_update(),
        get_path_telemetry(None, None),
        get_tunnel_node_hosts(),
        get_tunnels(list),
        get_users(&GetUsersParams::default()),
        get_users_summary(None),
        export_users("csv", &UserSelection::All),
        get_config_filter_options(),
        get_user_owners(),
        get_events(),
        get_webhooks(),
    );
    for node in panel
        .get_nodes(list)
        .await
        .map_or(Vec::new(), |page| page.items)
    {
        let id = node.id;
        println!("node {id} is {}", node.status);
        if node.status != "connected" {
            continue;
        }
        sweep!(
            failures,
            panel,
            get_node_stats(id, Window::Hours(24)),
            get_node_health(id, Window::Hours(24)),
            get_node_logs(id, None),
            get_node_info(id),
            get_node_connections(id),
            get_checkable_outbounds(id),
            get_route_test_form(id),
            get_node_certificate(id),
            get_node_tailnets(id),
            get_reality_check(id),
        );
    }
    assert!(failures.is_empty(), "undecodable answers: {failures:?}");
}

#[tokio::test]
#[ignore = "writes to a real panel"]
async fn user_lifecycle() {
    let panel = panel();
    let name = format!("sdk-test-{}", now());
    let body = UserCreate {
        all_templates: Some(true),
        volume: Some(1 << 30),
        expiry: Some(now() + 30 * DAY),
        device_limit: Some(2),
        group: Some("sdk-test".into()),
        ..UserCreate::new(&name)
    };

    let keyed = panel.idempotent(format!("{name}-create"));
    let user = keyed.create_user(&body).await.unwrap();
    let outcome = tokio::spawn(sell_and_manage(panel.clone(), keyed, body, user.clone())).await;
    panel.delete_user(user.id).await.unwrap();
    outcome.unwrap();
    assert!(panel.get_user(user.id).await.unwrap_err().is_not_found());
}

async fn sell_and_manage(panel: NxClient, keyed: NxClient, body: UserCreate, user: User) {
    let id = user.id;
    assert_eq!(user.status(), UserStatus::Active);
    assert_eq!(user.volume, 1 << 30);
    assert!(!user.sub_url.is_empty());

    let replayed = keyed.create_user(&body).await.unwrap();
    assert_eq!(replayed.id, id, "the key must replay the first answer");
    let taken = panel.create_user(&body).await.unwrap_err();
    assert!(taken.is_status(409), "duplicate name: {taken}");
    let found = panel.find_user_by_name(&user.name).await.unwrap();
    assert_eq!(found.map(|user| user.id), Some(id));

    let patch = UserPatch {
        volume: Some(2 << 30),
        ..UserPatch::default()
    };
    let patched = panel.patch_user(id, &patch).await.unwrap();
    assert_eq!(patched.volume, 2 << 30);
    assert_eq!(
        patched.device_limit, 2,
        "a patch must keep the other fields"
    );
    assert_eq!(patched.config["uuid"], user.config["uuid"]);

    let renewal = UserRenewal {
        days: Some(10),
        traffic: Some(1 << 30),
        reset_usage: Some(true),
        ..UserRenewal::default()
    };
    let renewed = panel.renew_user(id, &renewal).await.unwrap();
    assert_eq!(renewed.expiry, patched.expiry + 10 * DAY);
    assert_eq!(renewed.volume, 3 << 30);
    let fresh = UserRenewal {
        days: Some(5),
        fresh: Some(true),
        volume: Some(1 << 30),
        ..UserRenewal::default()
    };
    match panel.renew_user(id, &fresh).await {
        Ok(user) => assert!((user.expiry - now() - 5 * DAY).abs() < 120 && user.volume == 1 << 30),
        Err(err) => println!("fresh renewal: {err}"),
    }

    let ids = UserSelection::Ids(vec![id]);
    for op in [BulkOp::Disable, BulkOp::Enable] {
        assert_eq!(panel.bulk_users(&op, &ids).await.unwrap().affected, 1);
        let user = panel.get_user(id).await.unwrap();
        assert_eq!(user.enable, op == BulkOp::Enable);
    }

    let mut failures = Vec::new();
    sweep!(
        failures,
        panel,
        get_user_links(id),
        get_user_devices(id),
        get_user_connections(id),
        get_user_addresses(id),
        get_user_app_configs(id),
        get_user_node_usage(id, Window::Hours(24), None),
        get_user_stats(&user.name, Window::Hours(24), None),
        get_subscription(&user.sub_url),
        get_subscription_page(&user.sub_url),
        get_subscription_info(&user.sub_url),
    );
    assert!(failures.is_empty(), "undecodable answers: {failures:?}");

    let unlimited = UserPatch {
        volume: Some(0),
        expiry: Some(0),
        ..UserPatch::default()
    };
    panel.patch_user(id, &unlimited).await.unwrap();
    let reset = panel.reset_user_usage(id).await;
    println!("reset of an unlimited user: {:?}", reset.map(|_| ()));

    let old_url = user.sub_url.clone();
    let revoke = UserPatch {
        sub_id: Some(format!("sdktest{}", now())),
        ..UserPatch::default()
    };
    let moved = panel.patch_user(id, &revoke).await;
    let moved = moved.map(|user| user.sub_url != old_url);
    println!("new sub id changes the link: {moved:?}");
    let old = panel.get_subscription(&old_url).await.map(|_| ());
    println!("old link after a new sub id: {old:?}");

    let uuid = format!("00000000-0000-4000-8000-{:012}", now());
    for (config, expected) in [
        (json!({}), user.config["uuid"].clone()),
        (json!({ "uuid": uuid }), json!(uuid)),
    ] {
        let patch = UserPatch {
            config: Some(config),
            ..UserPatch::default()
        };
        let after = panel.patch_user(id, &patch).await.unwrap();
        assert_eq!(after.config["uuid"], expected);
        assert_eq!(after.config["password"], user.config["password"]);
    }
}

/// [`check`] that hands the row on.
fn row<T>(failures: &mut Vec<String>, name: &str, result: NxResult<T>) -> Option<T> {
    match result {
        Ok(row) => {
            println!("ok       {name}");
            Some(row)
        }
        Err(err) => {
            check::<T>(failures, name, Err(err));
            None
        }
    }
}

macro_rules! make {
    ($failures:ident, $panel:ident . $method:ident($($arg:expr),*)) => {
        row(&mut $failures, stringify!($method), $panel.$method($($arg),*).await)
    };
}

#[tokio::test]
#[ignore = "writes to a real panel"]
async fn configuration_lifecycle() {
    let panel = panel();
    let list = &ListParams::default();
    let name = format!("sdk-test-{}", now());
    let mut failures = Vec::new();

    let keys = make!(failures, panel.generate_reality_keypair(None));
    assert!(keys.is_none_or(|keys| !keys.private_key.expose().is_empty()));
    sweep!(
        failures,
        panel,
        generate_ech_keypair("example.com"),
        preview_link_names(None),
        preview_outbound_import("socks://127.0.0.1:1080#a"),
    );

    let mut inbound_body = InboundInput {
        tag: Some(name.clone()),
        r#type: Some("vless".into()),
        config: Some(json!({ "listen": "::", "listen_port": 24443 })),
        ..InboundInput::default()
    };
    let inbound = make!(failures, panel.create_inbound(&inbound_body));
    let outbound_body = OutboundInput {
        tag: Some(format!("{name}-out")),
        r#type: Some("direct".into()),
        config: Some(json!({})),
    };
    let outbound = make!(failures, panel.create_outbound(&outbound_body));
    let mut template_body = TemplateInput {
        name: Some(name.clone()),
        inbound_ids: Some(inbound.iter().map(|row| row.id).collect()),
        outbound_ids: Some(outbound.iter().map(|row| row.id).collect()),
        ..TemplateInput::default()
    };
    let template = make!(failures, panel.create_template(&template_body));
    let node_body = NodeInput {
        name: Some(name.clone()),
        address: Some("192.0.2.1".into()),
        template_id: template.as_ref().map(|row| row.id),
        ..NodeInput::default()
    };
    let node = make!(failures, panel.create_node(&node_body));
    let certificate_body = PanelCertificateInput {
        name: name.clone(),
        r#type: "self_signed".into(),
        sans: Some(vec!["example.com".into()]),
        ..PanelCertificateInput::default()
    };
    let certificate = make!(failures, panel.create_certificate(&certificate_body));

    if let Some(inbound) = &inbound {
        inbound_body.remark = Some("renamed".into());
        let updated = make!(failures, panel.update_inbound(inbound.id, &inbound_body));
        assert!(updated.is_none_or(|row| row.remark == "renamed"));
    }
    if let Some(template) = &template {
        template_body.remark = Some("renamed".into());
        let updated = make!(failures, panel.update_template(template.id, &template_body));
        println!(
            "update answers inbounds: {:?}",
            updated.map(|row| row.inbounds.len())
        );
        let stored = make!(failures, panel.get_templates(list));
        assert!(stored.is_none_or(|page| {
            let row = page.items.into_iter().find(|row| row.id == template.id);
            row.is_some_and(|row| row.remark == "renamed" && row.inbounds.len() == 1)
        }));

        let body = UserCreate {
            volume: Some(1 << 30),
            ..UserCreate::new(&name)
        }
        .with_templates(vec![template.id]);
        if let Some(user) = make!(failures, panel.create_user(&body)) {
            let links = make!(failures, panel.get_user_links(user.id));
            println!("links per user: {:?}", links.map(|links| links.len()));
            sweep!(
                failures,
                panel,
                get_user_app_configs(user.id),
                get_config_filter_options(),
                delete_user(user.id),
            );
        }
    }
    if let Some(node) = &node {
        let id = node.id;
        let (logs, info, connections, outbounds, form, tailnets) = tokio::join!(
            panel.get_node_logs(id, None),
            panel.get_node_info(id),
            panel.get_node_connections(id),
            panel.get_checkable_outbounds(id),
            panel.get_route_test_form(id),
            panel.get_node_tailnets(id),
        );
        check(&mut failures, "get_node_logs", logs);
        check(&mut failures, "get_node_info", info);
        check(&mut failures, "get_node_connections", connections);
        check(&mut failures, "get_checkable_outbounds", outbounds);
        check(&mut failures, "get_route_test_form", form);
        check(&mut failures, "get_node_tailnets", tailnets);
        sweep!(
            failures,
            panel,
            get_node_stats(id, Window::Hours(24)),
            get_node_health(id, Window::Hours(24)),
            get_node_certificate(id),
            get_reality_check(id),
            set_node_enabled(id, false),
            set_node_template(id, None),
            set_tunnel_node_hosts(id, &["192.0.2.2".into()]),
            get_tunnel_node_hosts(),
            reset_tunnel_node_hosts(id),
        );
    }
    sweep!(
        failures,
        panel,
        get_inbounds(list),
        get_outbounds(list),
        get_templates(list),
        get_nodes(list),
        get_certificates(list),
    );

    if let Some(row) = node {
        make!(failures, panel.delete_node(row.id));
    }
    if let Some(row) = template {
        make!(failures, panel.delete_template(row.id));
    }
    if let Some(row) = inbound {
        make!(failures, panel.delete_inbound(row.id));
    }
    if let Some(row) = outbound {
        make!(failures, panel.delete_outbound(row.id));
    }
    if let Some(row) = certificate {
        make!(failures, panel.delete_certificate(row.id));
    }
    assert!(failures.is_empty(), "undecodable answers: {failures:?}");
}

/// Most of these need a token whose role is `sudo`.
#[tokio::test]
#[ignore = "writes to a real panel"]
async fn administration_lifecycle() {
    let panel = panel();
    let name = format!("sdk-test-{}", now());
    let mut failures = Vec::new();

    let plan = PlanInput {
        name: Some(name.clone()),
        days: Some(30),
        volume: Some(1 << 30),
        all_templates: Some(true),
        ..PlanInput::default()
    };
    if let Some(row) = make!(failures, panel.create_plan(&plan)) {
        make!(failures, panel.update_plan(row.id, &plan));
        make!(failures, panel.delete_plan(row.id));
        assert_eq!((row.days, row.volume), (30, 1 << 30));
    }
    let webhook = WebhookInput {
        name: name.clone(),
        url: "https://example.com/hook".into(),
        enabled: Some(false),
        ..WebhookInput::default()
    };
    if let Some(row) = make!(failures, panel.create_webhook(&webhook)) {
        make!(failures, panel.rotate_webhook_secret(row.id));
        make!(failures, panel.get_webhook_deliveries(row.id, None));
        make!(failures, panel.delete_webhook(row.id));
    }
    let role = RoleInput {
        name: Some(name.clone()),
        base: Some("admin".into()),
        scopes: Some(vec!["users:read".into()]),
        ..RoleInput::default()
    };
    if let Some(row) = make!(failures, panel.create_role(&role)) {
        make!(failures, panel.delete_role(row.id));
    }
    let ban = CreateBanRequest {
        prefix: "203.0.113.7/32".into(),
        reason: Some(name.clone()),
        hours: Some(1),
    };
    if let Some(row) = make!(failures, panel.create_ban(&ban)) {
        make!(failures, panel.delete_ban(row.id));
    }
    let contents = BackupContents::default();
    if let Some(file) = make!(failures, panel.create_backup(contents, Some("sdk-test"))) {
        let preview = panel.preview_stored_backup(&file.name, Some("sdk-test"));
        check(&mut failures, "preview_stored_backup", preview.await);
        make!(failures, panel.download_stored_backup(&file.name));
        make!(failures, panel.delete_stored_backup(&file.name));
    }
    assert!(failures.is_empty(), "undecodable answers: {failures:?}");
}

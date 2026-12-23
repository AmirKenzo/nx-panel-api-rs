use nx_panel_api::client::{
    BackupContents, GetUsersParams, ListParams, Login, RestoreOptions, UserSelection, Window,
};
use nx_panel_api::models::*;
use nx_panel_api::{NxClient, NxError};
use serde_json::json;
use wiremock::matchers::{
    body_json, header, header_exists, method, path, query_param, query_param_is_missing,
};
use wiremock::{Mock, MockServer, ResponseTemplate};

const BASE: &str = "/secret-path";

fn client(server: &MockServer) -> NxClient {
    NxClient::new(&format!("{}{BASE}/", server.uri()), "tok").unwrap()
}

fn api(route: &str) -> String {
    format!("{BASE}/api/v1{route}")
}

fn user(id: i64, name: &str) -> serde_json::Value {
    json!({ "id": id, "name": name, "enable": true, "templateIds": null, "newField": 1 })
}

#[tokio::test]
async fn keeps_the_base_path_and_sends_the_token() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(api("/users/7")))
        .and(header("authorization", "Bearer tok"))
        .respond_with(ResponseTemplate::new(200).set_body_json(user(7, "alice")))
        .expect(1)
        .mount(&server)
        .await;
    let user = client(&server).get_user(7).await.unwrap();
    assert_eq!(user.name, "alice");
    assert!(user.template_ids.is_empty());
    assert_eq!(user.extra["newField"], 1);
}

#[tokio::test]
async fn create_sends_only_set_fields_and_the_idempotency_key() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(api("/users")))
        .and(header("idempotency-key", "order-42"))
        .and(body_json(json!({
            "name": "alice", "volume": 1024, "allTemplates": false, "templateIds": [3]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(user(1, "alice")))
        .expect(1)
        .mount(&server)
        .await;
    let body = UserCreate {
        volume: Some(1024),
        ..UserCreate::new("alice")
    }
    .with_templates(vec![3]);
    let created = client(&server)
        .idempotent("order-42")
        .create_user(&body)
        .await
        .unwrap();
    assert_eq!(created.id, 1);
}

#[tokio::test]
async fn patch_tells_unset_from_lifted_filter() {
    let unset = serde_json::to_value(UserPatch {
        volume: Some(0),
        ..UserPatch::default()
    });
    assert_eq!(unset.unwrap(), json!({ "volume": 0 }));
    let lifted = serde_json::to_value(UserPatch {
        config_filter: Some(None),
        ..UserPatch::default()
    });
    assert_eq!(lifted.unwrap(), json!({ "configFilter": null }));
}

#[tokio::test]
async fn reads_every_page() {
    let server = MockServer::start().await;
    let first: Vec<_> = (0..1000).map(|id| user(id, "u")).collect();
    for (offset, items) in [("0", first), ("1000", vec![user(1000, "last")])] {
        Mock::given(method("GET"))
            .and(path(api("/users")))
            .and(query_param("limit", "1000"))
            .and(query_param("offset", offset))
            .and(query_param("status", "active,limited"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "items": items, "total": 1001, "limit": 1000, "offset": 0
            })))
            .expect(1)
            .mount(&server)
            .await;
    }
    let params = GetUsersParams {
        status: vec![UserStatus::Active, UserStatus::Limited],
        ..GetUsersParams::default()
    };
    let users = client(&server).get_all_users(&params).await.unwrap();
    assert_eq!(users.len(), 1001);
}

#[tokio::test]
async fn find_by_name_ignores_partial_matches() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(api("/users")))
        .and(query_param("q", "ali"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [user(1, "alice"), user(2, "ali")], "total": 2, "limit": 1000, "offset": 0
        })))
        .mount(&server)
        .await;
    let found = client(&server).find_user_by_name("ali").await.unwrap();
    assert_eq!(found.unwrap().id, 2);
}

#[tokio::test]
async fn waits_out_a_rate_limit() {
    let server = MockServer::start().await;
    Mock::given(path(api("/me")))
        .respond_with(ResponseTemplate::new(429).insert_header("retry-after", "0"))
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(path(api("/me")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "scopes": null })))
        .expect(1)
        .mount(&server)
        .await;
    assert!(client(&server).get_me().await.is_ok());
}

#[tokio::test]
async fn returns_the_rate_limit_once_retries_run_out() {
    let server = MockServer::start().await;
    Mock::given(path(api("/me")))
        .respond_with(ResponseTemplate::new(429).insert_header("retry-after", "0"))
        .expect(1)
        .mount(&server)
        .await;
    let client = client(&server).with_rate_limit_retries(0);
    assert!(client.get_me().await.unwrap_err().is_rate_limited());
}

#[tokio::test]
async fn tells_a_running_key_from_a_taken_name() {
    let server = MockServer::start().await;
    let running = json!({ "error": "in progress", "inProgress": true });
    Mock::given(method("POST"))
        .and(header_exists("idempotency-key"))
        .respond_with(ResponseTemplate::new(409).set_body_json(running))
        .mount(&server)
        .await;
    let taken = json!({ "error": "a user named \"a\" already exists" });
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(409).set_body_json(taken))
        .mount(&server)
        .await;
    let client = client(&server);
    let user = UserCreate::new("a");
    let err = client.idempotent("k").create_user(&user).await.unwrap_err();
    assert!(err.is_in_progress());
    let err = client.create_user(&user).await.unwrap_err();
    assert!(err.is_status(409) && !err.is_in_progress());
    assert!(err.to_string().contains("already exists"));
}

#[tokio::test]
async fn errors_and_debug_leak_no_secret() {
    let server = MockServer::start().await;
    Mock::given(path(api("/me")))
        .respond_with(ResponseTemplate::new(200).set_body_string("tok-in-body"))
        .mount(&server)
        .await;
    let client = client(&server);
    let decode = client.get_me().await.unwrap_err();
    let refused = NxClient::new("http://127.0.0.1:1/secret-path", "tok")
        .unwrap()
        .get_me()
        .await
        .unwrap_err();
    for text in [
        format!("{client:?}"),
        format!("{decode:?} {decode}"),
        format!("{refused:?} {refused}"),
    ] {
        assert!(
            !text.contains("tok\"") && !text.contains("tok-in-body"),
            "{text}"
        );
        assert!(!text.contains("secret-path"), "{text}");
    }
    assert!(matches!(decode, NxError::Decode { .. }) && decode.is_outcome_unknown());
    assert!(!refused.is_outcome_unknown());
}

#[tokio::test]
async fn bulk_selects_by_ids_filter_or_all() {
    let server = MockServer::start().await;
    let done = ResponseTemplate::new(200).set_body_json(json!({ "affected": 1 }));
    Mock::given(path(api("/users/bulk/add-days")))
        .and(query_param_is_missing("all"))
        .and(body_json(json!({ "days": 3, "fromNow": true, "ids": [5] })))
        .respond_with(done.clone())
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(path(api("/users/bulk/disable")))
        .and(query_param("group", "trial"))
        .and(query_param_is_missing("limit"))
        .respond_with(done.clone())
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(path(api("/users/bulk/enable")))
        .and(query_param("all", "true"))
        .respond_with(done)
        .expect(1)
        .mount(&server)
        .await;
    let client = client(&server);
    let add_days = BulkOp::AddDays {
        days: 3,
        from_now: true,
    };
    let ids = UserSelection::Ids(vec![5]);
    assert_eq!(
        client.bulk_users(&add_days, &ids).await.unwrap().affected,
        1
    );
    let filter = UserSelection::Filter(Box::new(GetUsersParams {
        group: Some("trial".into()),
        limit: Some(1),
        ..GetUsersParams::default()
    }));
    client.bulk_users(&BulkOp::Disable, &filter).await.unwrap();
    client
        .bulk_users(&BulkOp::Enable, &UserSelection::All)
        .await
        .unwrap();
    let nobody = UserSelection::Ids(Vec::new());
    let result = client.bulk_users(&BulkOp::Delete, &nobody).await.unwrap();
    assert_eq!(result, BulkResult::default());
}

#[tokio::test]
async fn login_turns_the_cookie_into_a_session() {
    let server = MockServer::start().await;
    Mock::given(path(api("/login")))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("set-cookie", "nx_session=abc; Path=/; HttpOnly")
                .set_body_json(json!({ "id": 1, "username": "root" })),
        )
        .mount(&server)
        .await;
    Mock::given(path(api("/me/sessions")))
        .and(header("authorization", "Bearer abc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{ "id": 4 }])))
        .expect(1)
        .mount(&server)
        .await;
    let Login::Session(session) = client(&server).login("root", "pw", false).await.unwrap() else {
        panic!("expected a session");
    };
    assert_eq!(session.client.get_my_sessions().await.unwrap()[0].id, 4);
}

#[tokio::test]
async fn subscription_routes_never_send_the_token() {
    let server = MockServer::start().await;
    Mock::given(path("/sub/xyz/info"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "lang": "fa" })))
        .mount(&server)
        .await;
    let url = format!("{}/sub/xyz", server.uri());
    let info = client(&server).get_subscription_info(&url).await.unwrap();
    assert_eq!(info.lang, "fa");
    let requests = server.received_requests().await.unwrap();
    assert!(!requests[0].headers.contains_key("authorization"));
}

#[tokio::test]
async fn backup_routes_send_passphrase_archive_and_confirmation() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(api("/backup")))
        .and(header("x-backup-passphrase", "pw"))
        .and(query_param("history", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes([1u8, 2]))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(api("/backup/restore")))
        .and(query_param("confirm", "replace-database"))
        .and(query_param("keep_license", "false"))
        .and(header("content-type", "application/gzip"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "rows": 9 })))
        .expect(1)
        .mount(&server)
        .await;
    let client = client(&server);
    let contents = BackupContents {
        history: true,
        audit: false,
    };
    let archive = client.download_backup(contents, Some("pw")).await.unwrap();
    let options = RestoreOptions {
        keep_license: Some(false),
        ..RestoreOptions::default()
    };
    let restored = client.restore_backup(archive, None, options).await.unwrap();
    assert_eq!(restored.rows, 9);
}

#[tokio::test]
async fn escapes_path_and_query_values() {
    let server = MockServer::start().await;
    Mock::given(path(api("/users/1/devices/a%2Fb%3Fc")))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(path(api("/stats")))
        .and(query_param("tag", "a&b c"))
        .and(query_param("start", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "up": [1] })))
        .expect(1)
        .mount(&server)
        .await;
    let client = client(&server);
    client.delete_user_device(1, "a/b?c").await.unwrap();
    let window = Window::Range { start: 1, end: 2 };
    let series = client.get_user_stats("a&b c", window, None).await.unwrap();
    assert_eq!(series.up, [1]);
}

#[tokio::test]
async fn reads_bare_and_paged_lists() {
    let server = MockServer::start().await;
    Mock::given(path(api("/webhooks")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{ "id": 1 }])))
        .mount(&server)
        .await;
    Mock::given(path(api("/bans")))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "items": [{ "id": 2 }], "total": 1 })),
        )
        .mount(&server)
        .await;
    Mock::given(path(api("/templates")))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "items": null, "total": 0 })),
        )
        .mount(&server)
        .await;
    let client = client(&server);
    assert_eq!(client.get_webhooks().await.unwrap()[0].id, 1);
    assert_eq!(client.get_bans().await.unwrap()[0].id, 2);
    let templates = client.get_templates(&ListParams::default()).await.unwrap();
    assert!(templates.items.is_empty());
}

#[test]
fn status_follows_the_panel() {
    let base = User {
        enable: true,
        volume: 100,
        expiry: 1000,
        ..User::default()
    };
    assert_eq!(base.status_at(999), UserStatus::Active);
    assert_eq!(base.status_at(1000), UserStatus::Expired);
    let limited = User {
        up: 60,
        down: 40,
        ..base.clone()
    };
    assert_eq!(limited.status_at(1), UserStatus::Limited);
    assert_eq!(limited.remaining_traffic(), Some(0));
    let pending = User {
        duration: 86400,
        ..base.clone()
    };
    assert_eq!(pending.status_at(2000), UserStatus::Pending);
    for (reason, status) in [
        ("manual", UserStatus::Disabled),
        ("expiry", UserStatus::Expired),
        ("volume", UserStatus::Limited),
        ("resale-volume", UserStatus::Disabled),
    ] {
        let off = User {
            enable: false,
            disabled_reason: reason.into(),
            ..base.clone()
        };
        assert_eq!(off.status_at(1), status);
    }
}

#[test]
fn a_write_scope_includes_its_read() {
    let me = Me {
        scopes: vec!["users:write".into(), "stats:read".into()],
        ..Me::default()
    };
    assert!(me.has_scope("users:read") && me.has_scope("users:write"));
    assert!(me.has_scope("stats:read") && !me.has_scope("stats:write"));
    assert!(Me::default().has_scope("nodes:write"));
}

#[test]
fn an_input_built_from_a_row_drops_what_the_panel_owns() {
    let template: Template = serde_json::from_value(json!({
        "id": 4, "name": "main", "inbounds": [{ "id": 8 }], "createdAt": 5
    }))
    .unwrap();
    let input = serde_json::to_value(TemplateInput::from(template)).unwrap();
    assert_eq!(input["inboundIds"], json!([8]));
    assert_eq!(input["name"], "main");
    assert!(input.get("id").is_none() && input.get("createdAt").is_none());
}

#[tokio::test]
async fn a_node_without_a_certificate_answers_null() {
    let server = MockServer::start().await;
    Mock::given(path(api("/nodes/1/certificate")))
        .respond_with(ResponseTemplate::new(200).set_body_string("null"))
        .mount(&server)
        .await;
    let certificate = client(&server).get_node_certificate(1).await.unwrap();
    assert!(certificate.is_none());
}

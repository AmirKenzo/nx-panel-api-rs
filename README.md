# nx-panel-api

Async Rust client for the [NX panel](https://github.com/nx-panel) REST API: users, nodes,
templates, admins, addons, backups and the rest of `/api/v1`.

| Crate | NX panel |
|-------|----------|
| 0.1.0 | v0.4.0   |

The version is also in `nx_panel_api::PANEL_VERSION`. The routes follow the OpenAPI document a
v0.4.0 panel serves at `/api/openapi.yaml`. An older panel lacks some of them and answers `404`,
or `400` for a field it does not know. Response fields the crate does not know are ignored, or
kept in `extra` on `User`.

## Install

The crate is not on crates.io yet:

```toml
[dependencies]
nx-panel-api = { path = "../nx-panel-api-rs" }
```

Rust 1.88 or newer.

## Use

```rust,no_run
use nx_panel_api::NxClient;
use nx_panel_api::models::{UserCreate, UserRenewal};

# async fn run() -> nx_panel_api::NxResult<()> {
let panel = NxClient::new("https://panel.example.com:28431/secret-path", "API_TOKEN")?;

let order = UserCreate {
    volume: Some(50 << 30),
    duration: Some(30 * 86400),
    ..UserCreate::new("alice")
}
.with_templates(vec![1]);
let user = panel.idempotent("order-1042").create_user(&order).await?;
println!("{}", user.sub_url);

let renewal = UserRenewal {
    days: Some(30),
    reset_usage: Some(true),
    ..UserRenewal::default()
};
panel.idempotent("order-1043").renew_user(user.id, &renewal).await?;
# Ok(())
# }
```

The address includes the panel's secret base path. Create the token in the panel; selling users
needs `users:write`, `templates:read` and `stats:read`. `Me::has_scope` checks a token.
`NxClient::anonymous` with `login` gives an admin session instead, for the routes that are closed
to tokens.

A complete program is in [`examples/getting_started.rs`](examples/getting_started.rs).

## Things to know

- **TLS certificates are verified.** For a panel on a self-signed certificate, build the client
  with `HttpOptions { verify: false, .. }` and `NxClient::with_http`.
- **Writes are not retried**, except after a `429`. Use `idempotent(key)` with one key per write:
  sending the same write again within 24 hours returns the first answer. Without a key, repeating
  a renewal adds the time twice.
- **Change users with `patch_user`.** `replace_user` is a `PUT`: what you leave out is cleared,
  and a missing `enable` switches the user off.
- **Errors** are `NxError`, with helpers such as `is_over_cap` (`402`, the licence or role limit),
  `is_rate_limited` and `is_outcome_unknown` (the write may have happened). They do not show the
  panel's address or the token.
- `request` calls any route by hand.

Five routes have no method. The log streams `/nodes/{id}/logs/stream` and
`/nodes/install/jobs/{job}/stream` are WebSockets, and both have a polled equivalent.
`/login/oidc/callback` is a browser redirect. `GET` and `DELETE /mcp` always answer `405`.

## Test

```sh
cargo test
```

The live tests need a **test** panel, named in `.env` as described in
[`tests/live.rs`](tests/live.rs). They create and delete their own `sdk-test-*` rows:

```sh
cargo test --test live -- --ignored --nocapture --test-threads=1
```

## License

MIT. Method and field descriptions are adapted from the
[NX documentation](https://docs.nx-panel.org) (CC BY 4.0).

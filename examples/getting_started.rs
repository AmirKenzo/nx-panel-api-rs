//! Check the token, then list templates and the first users.
//!
//! ```sh
//! NX_PANEL_URL=https://panel.example.com:28431/secret-path NX_PANEL_TOKEN=... \
//!     cargo run --example getting_started
//! ```

use nx_panel_api::NxClient;
use nx_panel_api::client::{GetUsersParams, ListParams};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("NX_PANEL_URL")?;
    let token = std::env::var("NX_PANEL_TOKEN")?;
    let panel = NxClient::new(&url, token)?;

    let me = panel.get_me().await?;
    println!(
        "{} can edit users: {}",
        me.username,
        me.has_scope("users:write")
    );

    for template in panel.get_templates(&ListParams::default()).await?.items {
        println!("template {} {}", template.id, template.name);
    }

    let users = panel
        .get_users(&GetUsersParams {
            limit: Some(5),
            ..GetUsersParams::default()
        })
        .await?;
    println!("{} users in total", users.total);
    for user in users.items {
        println!("- {} ({})", user.name, user.status());
    }
    Ok(())
}

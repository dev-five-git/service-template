//! The admin: Yeollin CMS with the plugins of this service.
//!
//! Nothing but the list of plugins belongs here. A feature is a plugin in `plugins/`.

mod routes;

use std::env;

use include_dir::{Dir, include_dir};
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};
use yeollin::AuthConfig;

/// The screens. Empty until `bun run build` has made them.
static SCREENS: Dir = include_dir!("$CARGO_MANIFEST_DIR/.yeollin/app/out");

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,sqlx=warn"));
    tracing_subscriber::registry()
        .with(filter)
        // The build reads the list of plugins from stdout, so nothing else may be there.
        .with(fmt::layer().with_writer(std::io::stderr))
        .init();

    let set = |name: &str, default: &str| env::var(name).unwrap_or_else(|_| default.to_string());

    yeollin::yeollin_app! {
        // The menu and the list of plugins keep this order.
        plugins: [dashboard, example, site, audit_log, auth, trash, backup],
        openapi: "openapi.json",
        title: "Admin API",
        version: "0.1.0",
    }
    .host("0.0.0.0")
    .port(set("PORT", "3001").parse()?)
    // Empty is fine for the build. The server does not start with less than 32 bytes.
    .with_auth(AuthConfig::new(set("JWT_SECRET", "")))
    .with_storage_dir(set("YEOLLIN_STORAGE_DIR", "./storage"))
    .with_database_url(set("DATABASE_URL", "sqlite://./db.sqlite?mode=rwc"))
    .with_static(&SCREENS)
    .build()
    .run()
    .await
}

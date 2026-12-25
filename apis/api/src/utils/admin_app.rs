use subtle::ConstantTimeEq;
use vespera::axum::{
    extract::FromRequestParts,
    http::{StatusCode, request::Parts},
};

use super::AppState;

/// Same as in crates/service-api.
pub const ADMIN_KEY_HEADER: &str = "x-admin-key";

/// Only lets the plugins of `apps/admin` in.
///
/// Who is signed in there, and what they may do, is up to the plugin to check before it asks.
pub struct AdminApp;

impl FromRequestParts<AppState> for AdminApp {
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, StatusCode> {
        let key = state.config.admin_api_key.as_deref();
        let key = key.ok_or(StatusCode::NOT_FOUND)?;
        let sent = parts.headers.get(ADMIN_KEY_HEADER);
        let sent = sent.map_or(&b""[..], |sent| sent.as_bytes());
        match sent.ct_eq(key.as_bytes()).into() {
            true => Ok(Self),
            false => Err(StatusCode::UNAUTHORIZED),
        }
    }
}

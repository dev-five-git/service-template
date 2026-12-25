//! What the plugins of `apps/admin` ask for, below `/admin`.
//!
//! Every handler takes `AdminApp`. nginx.conf does not pass `/admin` on from outside either.

use serde::Serialize;
use vespera::{
    Schema,
    axum::{Json, extract::State},
};

use crate::utils::{AdminApp, AppState};

#[derive(Serialize, Schema)]
pub struct AdminStatus {
    /// Whether the database answers.
    pub database: bool,
}

/// How the service is doing
#[vespera::route(get, path = "/status", tags = ["admin"])]
pub async fn status(_: AdminApp, State(state): State<AppState>) -> Json<AdminStatus> {
    Json(AdminStatus {
        database: state.db.ping().await.is_ok(),
    })
}

#[cfg(test)]
mod tests {
    use rstest::rstest;
    use tower::ServiceExt;
    use vespera::axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    };

    use crate::{
        config::{Config, create_db_connection},
        utils::{ADMIN_KEY_HEADER, AppState},
    };

    #[rstest]
    #[case::the_admin(Some("a-key"), Some("a-key"), StatusCode::OK)]
    #[case::someone_else(Some("a-key"), None, StatusCode::UNAUTHORIZED)]
    #[case::a_wrong_key(Some("a-key"), Some("a-kez"), StatusCode::UNAUTHORIZED)]
    #[case::a_part_of_it(Some("a-key"), Some("a-k"), StatusCode::UNAUTHORIZED)]
    #[case::before_it_is_set_up(None, Some(""), StatusCode::NOT_FOUND)]
    #[tokio::test]
    async fn only_the_admin_gets_in(
        #[case] key: Option<&str>,
        #[case] sent: Option<&str>,
        #[case] expected: StatusCode,
    ) {
        let config = Config {
            database_url: "sqlite::memory:".to_string(),
            admin_api_key: key.map(str::to_string),
            port: 0,
        };
        let db = create_db_connection(&config.database_url).await;
        let mut request = Request::get("/admin/status");
        if let Some(sent) = sent {
            request = request.header(ADMIN_KEY_HEADER, sent);
        }
        let request = request.body(Body::empty()).unwrap();
        let answer = crate::router(AppState { db, config })
            .oneshot(request)
            .await
            .unwrap();

        assert_eq!(answer.status(), expected);
        if expected == StatusCode::OK {
            let body = to_bytes(answer.into_body(), 1024).await.unwrap();
            assert_eq!(body, r#"{"database":true}"#);
        }
    }
}

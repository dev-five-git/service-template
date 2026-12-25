use sea_orm::{Database, DatabaseConnection};
use std::env;

#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    /// What the plugins of `apps/admin` send along. Without one, `/admin` stays closed.
    pub admin_api_key: Option<String>,
    pub port: u16,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            // SQLite를 기본값으로 사용 (테스트용)
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite:./test.db?mode=rwc".to_string()),
            admin_api_key: env::var("ADMIN_API_KEY")
                .ok()
                .filter(|key| !key.is_empty())
                // Same as in crates/service-api, so that nothing has to be set up to develop.
                .or_else(|| cfg!(debug_assertions).then(|| "only-for-development".to_string())),
            port: env::var("PORT")
                .unwrap_or_else(|_| "8000".to_string())
                .parse()
                .expect("PORT must be a valid number"),
        }
    }
}

pub async fn create_db_connection(database_url: &str) -> DatabaseConnection {
    Database::connect(database_url)
        .await
        .expect("Failed to connect to database")
}

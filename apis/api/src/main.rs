mod config;
mod routes;
mod utils;

use crate::{
    config::{Config, create_db_connection},
    utils::AppState,
};
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;
use vespera::axum::{
    Router,
    http::{HeaderValue, Method},
};

fn router(state: AppState) -> Router {
    vespera::vespera!(openapi = "../../apps/front/openapi.json").with_state(state)
}

#[tokio::main]
async fn main() {
    let config = Config::from_env();

    let db = create_db_connection(&config.database_url).await;
    let port = config.port;
    let state = AppState { db, config };
    vespertide::vespertide_migration!(&state.db).await.unwrap();

    let app = router(state).layer(
        CorsLayer::new()
            .allow_origin("http://localhost:3000".parse::<HeaderValue>().unwrap())
            .allow_methods([
                Method::GET,
                Method::POST,
                Method::PUT,
                Method::PATCH,
                Method::DELETE,
                Method::OPTIONS,
            ])
            .allow_headers([
                vespera::axum::http::header::CONTENT_TYPE,
                vespera::axum::http::header::AUTHORIZATION,
            ])
            .allow_credentials(true),
    );

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("API server is running on port {}", port);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    vespera::axum::serve(listener, app).await.unwrap();
}

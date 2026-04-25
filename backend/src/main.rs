mod handlers;
mod middleware;
mod models;
mod routes;
mod utils;

use axum::http::Method;
use sqlx::PgPool;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};

use crate::routes::{create_router, AppState};
use crate::utils::config::Config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();
    
    let config = Config::from_env();
    tracing::info!("Starting server with config: {:?}", config);
    
    tracing::info!("Connecting to database...");
    let pool = PgPool::connect(&config.database_url).await?;
    tracing::info!("Database connected successfully");
    
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::OPTIONS])
        .allow_headers(Any)
        .allow_credentials(true);
    
    let state = AppState {
        pool: Arc::new(pool),
        config: Arc::new(config.clone()),
    };
    
    let app = create_router(state).layer(cors);
    
    let addr = format!("0.0.0.0:{}", config.port);
    tracing::info!("Server starting on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;
    
    Ok(())
}

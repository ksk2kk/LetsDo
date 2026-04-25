pub mod auth_routes;
pub mod user_routes;
pub mod team_routes;
pub mod invite_routes;
pub mod daily_log_routes;
pub mod share_routes;

use axum::Router;
use sqlx::PgPool;
use std::sync::Arc;

use crate::utils::config::Config;

#[derive(Clone, axum::extract::FromRef)]
pub struct AppState {
    pub pool: Arc<PgPool>,
    pub config: Arc<Config>,
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .nest("/api/auth", auth_routes::auth_routes())
        .nest("/api/users", user_routes::user_routes())
        .nest("/api/teams", team_routes::team_routes())
        .nest("/api/invites", invite_routes::invite_routes())
        .nest("/api/logs", daily_log_routes::daily_log_routes())
        .nest("/api/shares", share_routes::share_routes())
        .with_state(state)
}

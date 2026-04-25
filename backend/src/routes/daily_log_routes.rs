use axum::{
    routing::{get, post, put, delete},
    Router,
};

use crate::handlers::daily_log_handler::{
    create_log, get_my_logs, get_team_logs, get_log, update_log, delete_log,
};
use crate::routes::AppState;

pub fn daily_log_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(create_log))
        .route("/me", get(get_my_logs))
        .route("/team/:team_id", get(get_team_logs))
        .route("/:log_id", get(get_log))
        .route("/:log_id", put(update_log))
        .route("/:log_id", delete(delete_log))
}

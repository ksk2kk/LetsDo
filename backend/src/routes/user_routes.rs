use axum::{
    routing::{get, put},
    Router,
};

use crate::handlers::user_handler::{update_user, search_users};
use crate::routes::AppState;

pub fn user_routes() -> Router<AppState> {
    Router::new()
        .route("/me", put(update_user))
        .route("/search", get(search_users))
}

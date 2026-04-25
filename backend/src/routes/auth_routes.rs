use axum::{
    routing::{get, post},
    Router,
};

use crate::handlers::auth_handler::{register, login, get_me};
use crate::routes::AppState;

pub fn auth_routes() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/me", get(get_me))
}

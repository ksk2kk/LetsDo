use axum::{
    routing::{get, post, delete},
    Router,
};

use crate::handlers::share_handler::{
    create_share, get_share, get_my_shares, revoke_share,
};
use crate::routes::AppState;

pub fn share_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(create_share))
        .route("/me", get(get_my_shares))
        .route("/:token", get(get_share))
        .route("/:share_id", delete(revoke_share))
}

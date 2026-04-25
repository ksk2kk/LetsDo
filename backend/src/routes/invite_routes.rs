use axum::{
    routing::{get, post, put, delete},
    Router,
};

use crate::handlers::invite_handler::{
    create_invite, get_my_invites, get_sent_invites, respond_invite, cancel_invite,
};
use crate::routes::AppState;

pub fn invite_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(create_invite))
        .route("/me", get(get_my_invites))
        .route("/team/:team_id", get(get_sent_invites))
        .route("/:invite_id/respond", put(respond_invite))
        .route("/:invite_id", delete(cancel_invite))
}

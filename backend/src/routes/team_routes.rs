use axum::{
    routing::{get, post, put, delete},
    Router,
};

use crate::handlers::team_handler::{
    create_team, get_my_teams, get_team, update_team, delete_team,
    get_team_members, remove_member, update_member_role,
};
use crate::routes::AppState;

pub fn team_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(create_team))
        .route("/", get(get_my_teams))
        .route("/:team_id", get(get_team))
        .route("/:team_id", put(update_team))
        .route("/:team_id", delete(delete_team))
        .route("/:team_id/members", get(get_team_members))
        .route("/:team_id/members/:user_id", delete(remove_member))
        .route("/:team_id/members/:user_id/role", put(update_member_role))
}

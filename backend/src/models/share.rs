use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Share {
    pub id: Uuid,
    pub log_id: Uuid,
    pub shared_by: Uuid,
    pub shared_to_team_id: Option<Uuid>,
    pub share_token: String,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateShareRequest {
    pub log_id: Uuid,
    pub share_to_team_id: Option<Uuid>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareResponse {
    pub id: Uuid,
    pub log_id: Uuid,
    pub share_token: String,
    pub share_url: String,
    pub shared_by: Uuid,
    pub shared_by_name: String,
    pub shared_to_team_id: Option<Uuid>,
    pub shared_to_team_name: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

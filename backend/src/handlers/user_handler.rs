use axum::{
    extract::State,
    Json,
};
use sqlx::PgPool;
use std::sync::Arc;

use crate::middleware::auth::AuthUser;
use crate::models::user::{UpdateUserRequest, User, UserResponse};
use crate::utils::error::AppError;
use crate::utils::response::ApiResponse;

pub async fn update_user(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Json(req): Json<UpdateUserRequest>,
) -> Result<ApiResponse<UserResponse>, AppError> {
    let mut user = sqlx::query_as::<_, User>(
        "SELECT id, email, username, password_hash, avatar, created_at, updated_at 
         FROM users WHERE id = $1"
    )
    .bind(auth_user.id)
    .fetch_one(&*pool)
    .await?;
    
    if let Some(username) = req.username {
        if !username.is_empty() {
            user.username = username;
        }
    }
    
    if let Some(avatar) = req.avatar {
        user.avatar = Some(avatar);
    }
    
    let updated_user = sqlx::query_as::<_, User>(
        "UPDATE users SET username = $1, avatar = $2, updated_at = NOW() 
         WHERE id = $3 
         RETURNING id, email, username, password_hash, avatar, created_at, updated_at"
    )
    .bind(&user.username)
    .bind(&user.avatar)
    .bind(auth_user.id)
    .fetch_one(&*pool)
    .await?;
    
    Ok(ApiResponse::ok(UserResponse::from(updated_user)))
}

pub async fn search_users(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    query: String,
) -> Result<ApiResponse<Vec<UserResponse>>, AppError> {
    if query.len() < 2 {
        return Err(AppError::Validation("Search query must be at least 2 characters".to_string()));
    }
    
    let search_pattern = format!("%{}%", query);
    
    let users = sqlx::query_as::<_, User>(
        "SELECT id, email, username, password_hash, avatar, created_at, updated_at 
         FROM users 
         WHERE (username ILIKE $1 OR email ILIKE $1) AND id != $2 
         LIMIT 20"
    )
    .bind(&search_pattern)
    .bind(auth_user.id)
    .fetch_all(&*pool)
    .await?;
    
    let response: Vec<UserResponse> = users.into_iter().map(UserResponse::from).collect();
    
    Ok(ApiResponse::ok(response))
}

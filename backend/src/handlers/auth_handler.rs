use axum::{
    extract::State,
    Json,
};
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

use crate::models::user::{CreateUserRequest, LoginRequest, LoginResponse, User, UserResponse};
use crate::middleware::auth::AuthUser;
use crate::utils::config::Config;
use crate::utils::error::AppError;
use crate::utils::jwt::generate_token;
use crate::utils::password::{hash_password, verify_password};
use crate::utils::response::ApiResponse;

pub async fn register(
    State(pool): State<Arc<PgPool>>,
    Json(req): Json<CreateUserRequest>,
) -> Result<ApiResponse<LoginResponse>, AppError> {
    if req.email.is_empty() || req.username.is_empty() || req.password.is_empty() {
        return Err(AppError::Validation("All fields are required".to_string()));
    }
    
    if req.password.len() < 6 {
        return Err(AppError::Validation("Password must be at least 6 characters".to_string()));
    }
    
    let existing_user = sqlx::query_as::<_, User>(
        "SELECT id, email, username, password_hash, avatar, created_at, updated_at 
         FROM users WHERE email = $1"
    )
    .bind(&req.email)
    .fetch_optional(&*pool)
    .await?;
    
    if existing_user.is_some() {
        return Err(AppError::Conflict("Email already registered".to_string()));
    }
    
    let password_hash = hash_password(&req.password)?;
    let user_id = Uuid::new_v4();
    
    let user = sqlx::query_as::<_, User>(
        "INSERT INTO users (id, email, username, password_hash) 
         VALUES ($1, $2, $3, $4) 
         RETURNING id, email, username, password_hash, avatar, created_at, updated_at"
    )
    .bind(user_id)
    .bind(&req.email)
    .bind(&req.username)
    .bind(&password_hash)
    .fetch_one(&*pool)
    .await?;
    
    let config = Config::from_env();
    let token = generate_token(user.id, &config)?;
    
    let response = LoginResponse {
        token,
        user: UserResponse::from(user),
    };
    
    Ok(ApiResponse::created(response))
}

pub async fn login(
    State(pool): State<Arc<PgPool>>,
    Json(req): Json<LoginRequest>,
) -> Result<ApiResponse<LoginResponse>, AppError> {
    let user = sqlx::query_as::<_, User>(
        "SELECT id, email, username, password_hash, avatar, created_at, updated_at 
         FROM users WHERE email = $1"
    )
    .bind(&req.email)
    .fetch_optional(&*pool)
    .await?;
    
    let user = match user {
        Some(u) => u,
        None => return Err(AppError::Unauthorized("Invalid email or password".to_string())),
    };
    
    if !verify_password(&req.password, &user.password_hash)? {
        return Err(AppError::Unauthorized("Invalid email or password".to_string()));
    }
    
    let config = Config::from_env();
    let token = generate_token(user.id, &config)?;
    
    let response = LoginResponse {
        token,
        user: UserResponse::from(user),
    };
    
    Ok(ApiResponse::ok(response))
}

pub async fn get_me(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
) -> Result<ApiResponse<UserResponse>, AppError> {
    let user = sqlx::query_as::<_, User>(
        "SELECT id, email, username, password_hash, avatar, created_at, updated_at 
         FROM users WHERE id = $1"
    )
    .bind(auth_user.id)
    .fetch_one(&*pool)
    .await?;
    
    Ok(ApiResponse::ok(UserResponse::from(user)))
}

use axum::{
    extract::{Path, State},
    Json,
};
use chrono::Utc;
use rand::Rng;
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

use crate::middleware::auth::{AuthUser, OptionalAuthUser};
use crate::models::daily_log::DailyLog;
use crate::models::share::{CreateShareRequest, Share, ShareResponse};
use crate::models::team::Team;
use crate::models::user::User;
use crate::utils::error::AppError;
use crate::utils::response::ApiResponse;

fn generate_share_token() -> String {
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    const TOKEN_LEN: usize = 32;
    
    let mut rng = rand::thread_rng();
    (0..TOKEN_LEN)
        .map(|_| {
            let idx = rng.gen_range(0..CHARSET.len());
            CHARSET[idx] as char
        })
        .collect()
}

pub async fn create_share(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Json(req): Json<CreateShareRequest>,
) -> Result<ApiResponse<ShareResponse>, AppError> {
    let log = sqlx::query_as::<_, DailyLog>(
        "SELECT id, user_id, team_id, content, date, created_at, updated_at 
         FROM daily_logs WHERE id = $1"
    )
    .bind(req.log_id)
    .fetch_optional(&*pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Log not found".to_string()))?;
    
    if log.user_id != auth_user.id {
        return Err(AppError::Forbidden("You can only share your own logs".to_string()));
    }
    
    if let Some(share_to_team_id) = req.share_to_team_id {
        let is_member = sqlx::query(
            "SELECT 1 FROM team_members WHERE team_id = $1 AND user_id = $2"
        )
        .bind(share_to_team_id)
        .bind(auth_user.id)
        .fetch_optional(&*pool)
        .await?;
        
        if is_member.is_none() {
            return Err(AppError::Forbidden("You are not a member of this team".to_string()));
        }
    }
    
    let share_token = generate_share_token();
    let share_id = Uuid::new_v4();
    
    let share = sqlx::query_as::<_, Share>(
        "INSERT INTO shares (id, log_id, shared_by, shared_to_team_id, share_token, expires_at) 
         VALUES ($1, $2, $3, $4, $5, $6) 
         RETURNING id, log_id, shared_by, shared_to_team_id, share_token, expires_at, created_at"
    )
    .bind(share_id)
    .bind(req.log_id)
    .bind(auth_user.id)
    .bind(req.share_to_team_id)
    .bind(&share_token)
    .bind(req.expires_at)
    .fetch_one(&*pool)
    .await?;
    
    let share_url = format!("/share/{}", share_token);
    
    let shared_by_name = auth_user.username;
    
    let shared_to_team_name = if let Some(team_id) = share.shared_to_team_id {
        let team = sqlx::query_as::<_, Team>(
            "SELECT id, name, description, owner_id, created_at, updated_at 
             FROM teams WHERE id = $1"
        )
        .bind(team_id)
        .fetch_optional(&*pool)
        .await?;
        team.map(|t| t.name)
    } else {
        None
    };
    
    let response = ShareResponse {
        id: share.id,
        log_id: share.log_id,
        share_token: share.share_token,
        share_url,
        shared_by: share.shared_by,
        shared_by_name,
        shared_to_team_id: share.shared_to_team_id,
        shared_to_team_name,
        expires_at: share.expires_at,
        created_at: share.created_at,
    };
    
    Ok(ApiResponse::created(response))
}

pub async fn get_share(
    optional_auth: OptionalAuthUser,
    State(pool): State<Arc<PgPool>>,
    Path(token): Path<String>,
) -> Result<ApiResponse<ShareResponse>, AppError> {
    let share = sqlx::query_as::<_, Share>(
        "SELECT id, log_id, shared_by, shared_to_team_id, share_token, expires_at, created_at 
         FROM shares WHERE share_token = $1"
    )
    .bind(&token)
    .fetch_optional(&*pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Share not found".to_string()))?;
    
    if let Some(expires_at) = share.expires_at {
        if Utc::now() > expires_at {
            return Err(AppError::Forbidden("This share has expired".to_string()));
        }
    }
    
    if let Some(team_id) = share.shared_to_team_id {
        if let Some(ref auth_user) = optional_auth.user {
            let is_member = sqlx::query(
                "SELECT 1 FROM team_members WHERE team_id = $1 AND user_id = $2"
            )
            .bind(team_id)
            .bind(auth_user.id)
            .fetch_optional(&*pool)
            .await?;
            
            if is_member.is_none() {
                return Err(AppError::Forbidden("You don't have permission to view this share".to_string()));
            }
        } else {
            return Err(AppError::Unauthorized("Authentication required".to_string()));
        }
    }
    
    let shared_by = sqlx::query_as::<_, User>(
        "SELECT id, email, username, password_hash, avatar, created_at, updated_at 
         FROM users WHERE id = $1"
    )
    .bind(share.shared_by)
    .fetch_one(&*pool)
    .await?;
    
    let share_url = format!("/share/{}", share.share_token);
    
    let shared_to_team_name = if let Some(team_id) = share.shared_to_team_id {
        let team = sqlx::query_as::<_, Team>(
            "SELECT id, name, description, owner_id, created_at, updated_at 
             FROM teams WHERE id = $1"
        )
        .bind(team_id)
        .fetch_optional(&*pool)
        .await?;
        team.map(|t| t.name)
    } else {
        None
    };
    
    let response = ShareResponse {
        id: share.id,
        log_id: share.log_id,
        share_token: share.share_token,
        share_url,
        shared_by: share.shared_by,
        shared_by_name: shared_by.username,
        shared_to_team_id: share.shared_to_team_id,
        shared_to_team_name,
        expires_at: share.expires_at,
        created_at: share.created_at,
    };
    
    Ok(ApiResponse::ok(response))
}

pub async fn get_my_shares(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
) -> Result<ApiResponse<Vec<ShareResponse>>, AppError> {
    let shares = sqlx::query_as::<_, Share>(
        "SELECT id, log_id, shared_by, shared_to_team_id, share_token, expires_at, created_at 
         FROM shares WHERE shared_by = $1 
         ORDER BY created_at DESC"
    )
    .bind(auth_user.id)
    .fetch_all(&*pool)
    .await?;
    
    let mut responses = Vec::with_capacity(shares.len());
    
    for share in shares {
        let shared_to_team_name = if let Some(team_id) = share.shared_to_team_id {
            let team = sqlx::query_as::<_, Team>(
                "SELECT id, name, description, owner_id, created_at, updated_at 
                 FROM teams WHERE id = $1"
            )
            .bind(team_id)
            .fetch_optional(&*pool)
            .await?;
            team.map(|t| t.name)
        } else {
            None
        };
        
        let share_url = format!("/share/{}", share.share_token);
        
        responses.push(ShareResponse {
            id: share.id,
            log_id: share.log_id,
            share_token: share.share_token,
            share_url,
            shared_by: share.shared_by,
            shared_by_name: auth_user.username.clone(),
            shared_to_team_id: share.shared_to_team_id,
            shared_to_team_name,
            expires_at: share.expires_at,
            created_at: share.created_at,
        });
    }
    
    Ok(ApiResponse::ok(responses))
}

pub async fn revoke_share(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Path(share_id): Path<Uuid>,
) -> Result<ApiResponse<()>, AppError> {
    let share = sqlx::query_as::<_, Share>(
        "SELECT id, log_id, shared_by, shared_to_team_id, share_token, expires_at, created_at 
         FROM shares WHERE id = $1"
    )
    .bind(share_id)
    .fetch_optional(&*pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Share not found".to_string()))?;
    
    if share.shared_by != auth_user.id {
        return Err(AppError::Forbidden("You can only revoke your own shares".to_string()));
    }
    
    sqlx::query("DELETE FROM shares WHERE id = $1")
        .bind(share_id)
        .execute(&*pool)
        .await?;
    
    Ok(ApiResponse::no_content())
}

use axum::{
    extract::{Path, Query, State},
    Json,
};
use chrono::{NaiveDate, Utc};
use serde::Deserialize;
use sqlx::{FromRow, PgPool};
use std::sync::Arc;
use uuid::Uuid;

use crate::middleware::auth::AuthUser;
use crate::models::daily_log::{CreateDailyLogRequest, DailyLog, DailyLogResponse, UpdateDailyLogRequest};
use crate::models::team::Team;
use crate::models::user::User;
use crate::utils::error::AppError;
use crate::utils::response::ApiResponse;

#[derive(Debug, Clone, Deserialize)]
pub struct DateQuery {
    pub date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TeamDateQuery {
    pub date: Option<NaiveDate>,
}

#[derive(Debug, FromRow)]
struct LogWithUser {
    id: Uuid,
    user_id: Uuid,
    team_id: Option<Uuid>,
    content: String,
    date: NaiveDate,
    created_at: chrono::DateTime<Utc>,
    updated_at: chrono::DateTime<Utc>,
    username: String,
    avatar: Option<String>,
}

pub async fn create_log(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Json(req): Json<CreateDailyLogRequest>,
) -> Result<ApiResponse<DailyLogResponse>, AppError> {
    if req.content.is_empty() {
        return Err(AppError::Validation("Content is required".to_string()));
    }
    
    if let Some(team_id) = req.team_id {
        let is_member = sqlx::query(
            "SELECT 1 FROM team_members WHERE team_id = $1 AND user_id = $2"
        )
        .bind(team_id)
        .bind(auth_user.id)
        .fetch_optional(&*pool)
        .await?;
        
        if is_member.is_none() {
            return Err(AppError::Forbidden("You are not a member of this team".to_string()));
        }
    }
    
    let log_date = req.date.unwrap_or_else(|| Utc::now().date_naive());
    let log_id = Uuid::new_v4();
    
    let log = sqlx::query_as::<_, DailyLog>(
        "INSERT INTO daily_logs (id, user_id, team_id, content, date) 
         VALUES ($1, $2, $3, $4, $5) 
         RETURNING id, user_id, team_id, content, date, created_at, updated_at"
    )
    .bind(log_id)
    .bind(auth_user.id)
    .bind(req.team_id)
    .bind(&req.content)
    .bind(log_date)
    .fetch_one(&*pool)
    .await?;
    
    let response = build_log_response(&log, &auth_user.username, None, &pool).await?;
    
    Ok(ApiResponse::created(response))
}

pub async fn get_my_logs(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Query(query): Query<DateQuery>,
) -> Result<ApiResponse<Vec<DailyLogResponse>>, AppError> {
    let date = query.date.unwrap_or_else(|| Utc::now().date_naive());
    
    let logs = sqlx::query_as::<_, DailyLog>(
        "SELECT id, user_id, team_id, content, date, created_at, updated_at 
         FROM daily_logs 
         WHERE user_id = $1 AND date = $2 
         ORDER BY created_at DESC"
    )
    .bind(auth_user.id)
    .bind(date)
    .fetch_all(&*pool)
    .await?;
    
    let mut responses = Vec::with_capacity(logs.len());
    for log in logs {
        let response = build_log_response(&log, &auth_user.username, None, &pool).await?;
        responses.push(response);
    }
    
    Ok(ApiResponse::ok(responses))
}

pub async fn get_team_logs(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Path(team_id): Path<Uuid>,
    Query(query): Query<TeamDateQuery>,
) -> Result<ApiResponse<Vec<DailyLogResponse>>, AppError> {
    let is_member = sqlx::query(
        "SELECT 1 FROM team_members WHERE team_id = $1 AND user_id = $2"
    )
    .bind(team_id)
    .bind(auth_user.id)
    .fetch_optional(&*pool)
    .await?;
    
    if is_member.is_none() {
        return Err(AppError::Forbidden("You are not a member of this team".to_string()));
    }
    
    let date = query.date.unwrap_or_else(|| Utc::now().date_naive());
    
    let logs_with_users = sqlx::query_as::<_, LogWithUser>(
        "SELECT dl.id, dl.user_id, dl.team_id, dl.content, dl.date, dl.created_at, dl.updated_at,
                u.username, u.avatar
         FROM daily_logs dl
         JOIN users u ON dl.user_id = u.id
         WHERE dl.team_id = $1 AND dl.date = $2 
         ORDER BY dl.created_at DESC"
    )
    .bind(team_id)
    .bind(date)
    .fetch_all(&*pool)
    .await?;
    
    let team = sqlx::query_as::<_, Team>(
        "SELECT id, name, description, owner_id, created_at, updated_at 
         FROM teams WHERE id = $1"
    )
    .bind(team_id)
    .fetch_one(&*pool)
    .await?;
    
    let mut responses = Vec::with_capacity(logs_with_users.len());
    for log_with_user in logs_with_users {
        let is_shared = sqlx::query(
            "SELECT 1 FROM shares WHERE log_id = $1 AND shared_to_team_id = $2"
        )
        .bind(log_with_user.id)
        .bind(team_id)
        .fetch_optional(&*pool)
        .await?
        .is_some();
        
        responses.push(DailyLogResponse {
            id: log_with_user.id,
            user_id: log_with_user.user_id,
            username: log_with_user.username,
            avatar: log_with_user.avatar,
            team_id: log_with_user.team_id,
            team_name: Some(team.name.clone()),
            content: log_with_user.content,
            date: log_with_user.date,
            is_shared,
            created_at: log_with_user.created_at,
            updated_at: log_with_user.updated_at,
        });
    }
    
    Ok(ApiResponse::ok(responses))
}

pub async fn get_log(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Path(log_id): Path<Uuid>,
) -> Result<ApiResponse<DailyLogResponse>, AppError> {
    let log = sqlx::query_as::<_, DailyLog>(
        "SELECT id, user_id, team_id, content, date, created_at, updated_at 
         FROM daily_logs WHERE id = $1"
    )
    .bind(log_id)
    .fetch_optional(&*pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Log not found".to_string()))?;
    
    if log.user_id != auth_user.id {
        if let Some(team_id) = log.team_id {
            let is_member = sqlx::query(
                "SELECT 1 FROM team_members WHERE team_id = $1 AND user_id = $2"
            )
            .bind(team_id)
            .bind(auth_user.id)
            .fetch_optional(&*pool)
            .await?;
            
            if is_member.is_none() {
                return Err(AppError::Forbidden("You don't have permission to view this log".to_string()));
            }
        } else {
            return Err(AppError::Forbidden("You don't have permission to view this log".to_string()));
        }
    }
    
    let user = sqlx::query_as::<_, User>(
        "SELECT id, email, username, password_hash, avatar, created_at, updated_at 
         FROM users WHERE id = $1"
    )
    .bind(log.user_id)
    .fetch_one(&*pool)
    .await?;
    
    let response = build_log_response(&log, &user.username, user.avatar, &pool).await?;
    
    Ok(ApiResponse::ok(response))
}

pub async fn update_log(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Path(log_id): Path<Uuid>,
    Json(req): Json<UpdateDailyLogRequest>,
) -> Result<ApiResponse<DailyLogResponse>, AppError> {
    let log = sqlx::query_as::<_, DailyLog>(
        "SELECT id, user_id, team_id, content, date, created_at, updated_at 
         FROM daily_logs WHERE id = $1"
    )
    .bind(log_id)
    .fetch_optional(&*pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Log not found".to_string()))?;
    
    if log.user_id != auth_user.id {
        return Err(AppError::Forbidden("You can only update your own logs".to_string()));
    }
    
    let mut new_content = log.content;
    let mut new_team_id = log.team_id;
    
    if let Some(content) = req.content {
        if !content.is_empty() {
            new_content = content;
        }
    }
    
    if let Some(team_id_opt) = req.team_id {
        if let Some(team_id) = team_id_opt {
            let is_member = sqlx::query(
                "SELECT 1 FROM team_members WHERE team_id = $1 AND user_id = $2"
            )
            .bind(team_id)
            .bind(auth_user.id)
            .fetch_optional(&*pool)
            .await?;
            
            if is_member.is_none() {
                return Err(AppError::Forbidden("You are not a member of this team".to_string()));
            }
        }
        new_team_id = team_id_opt;
    }
    
    let updated_log = sqlx::query_as::<_, DailyLog>(
        "UPDATE daily_logs SET content = $1, team_id = $2, updated_at = NOW() 
         WHERE id = $3 
         RETURNING id, user_id, team_id, content, date, created_at, updated_at"
    )
    .bind(&new_content)
    .bind(new_team_id)
    .bind(log_id)
    .fetch_one(&*pool)
    .await?;
    
    let user = sqlx::query_as::<_, User>(
        "SELECT id, email, username, password_hash, avatar, created_at, updated_at 
         FROM users WHERE id = $1"
    )
    .bind(auth_user.id)
    .fetch_one(&*pool)
    .await?;
    
    let response = build_log_response(&updated_log, &user.username, user.avatar, &pool).await?;
    
    Ok(ApiResponse::ok(response))
}

pub async fn delete_log(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Path(log_id): Path<Uuid>,
) -> Result<ApiResponse<()>, AppError> {
    let log = sqlx::query_as::<_, DailyLog>(
        "SELECT id, user_id, team_id, content, date, created_at, updated_at 
         FROM daily_logs WHERE id = $1"
    )
    .bind(log_id)
    .fetch_optional(&*pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Log not found".to_string()))?;
    
    if log.user_id != auth_user.id {
        return Err(AppError::Forbidden("You can only delete your own logs".to_string()));
    }
    
    sqlx::query("DELETE FROM shares WHERE log_id = $1")
        .bind(log_id)
        .execute(&*pool)
        .await?;
    
    sqlx::query("DELETE FROM daily_logs WHERE id = $1")
        .bind(log_id)
        .execute(&*pool)
        .await?;
    
    Ok(ApiResponse::no_content())
}

async fn build_log_response(
    log: &DailyLog,
    username: &str,
    avatar: Option<String>,
    pool: &PgPool,
) -> Result<DailyLogResponse, AppError> {
    let team_name = if let Some(team_id) = log.team_id {
        let team = sqlx::query_as::<_, Team>(
            "SELECT id, name, description, owner_id, created_at, updated_at 
             FROM teams WHERE id = $1"
        )
        .bind(team_id)
        .fetch_optional(pool)
        .await?;
        team.map(|t| t.name)
    } else {
        None
    };
    
    let is_shared = if let Some(team_id) = log.team_id {
        sqlx::query(
            "SELECT 1 FROM shares WHERE log_id = $1 AND shared_to_team_id = $2"
        )
        .bind(log.id)
        .bind(team_id)
        .fetch_optional(pool)
        .await?
        .is_some()
    } else {
        sqlx::query(
            "SELECT 1 FROM shares WHERE log_id = $1"
        )
        .bind(log.id)
        .fetch_optional(pool)
        .await?
        .is_some()
    };
    
    Ok(DailyLogResponse {
        id: log.id,
        user_id: log.user_id,
        username: username.to_string(),
        avatar,
        team_id: log.team_id,
        team_name,
        content: log.content.clone(),
        date: log.date,
        is_shared,
        created_at: log.created_at,
        updated_at: log.updated_at,
    })
}

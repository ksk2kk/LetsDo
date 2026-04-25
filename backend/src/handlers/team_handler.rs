use axum::{
    extract::{Path, State},
    Json,
};
use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use std::sync::Arc;
use uuid::Uuid;

use crate::middleware::auth::AuthUser;
use crate::models::team::{CreateTeamRequest, Team, TeamResponse, UpdateTeamRequest};
use crate::models::team_member::{MemberRole, TeamMember, TeamMemberResponse, UpdateMemberRoleRequest};
use crate::models::user::User;
use crate::utils::error::AppError;
use crate::utils::response::ApiResponse;

#[derive(Debug, FromRow)]
struct TeamMemberWithUser {
    id: Uuid,
    team_id: Uuid,
    user_id: Uuid,
    role: MemberRole,
    joined_at: DateTime<Utc>,
    username: String,
    avatar: Option<String>,
}

#[derive(Debug, FromRow)]
struct TeamWithInfo {
    id: Uuid,
    name: String,
    description: Option<String>,
    owner_id: Uuid,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    owner_name: String,
    member_count: i64,
}

pub async fn create_team(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Json(req): Json<CreateTeamRequest>,
) -> Result<ApiResponse<TeamResponse>, AppError> {
    if req.name.is_empty() {
        return Err(AppError::Validation("Team name is required".to_string()));
    }
    
    let team_id = Uuid::new_v4();
    
    let team = sqlx::query_as::<_, Team>(
        "INSERT INTO teams (id, name, description, owner_id) 
         VALUES ($1, $2, $3, $4) 
         RETURNING id, name, description, owner_id, created_at, updated_at"
    )
    .bind(team_id)
    .bind(&req.name)
    .bind(&req.description)
    .bind(auth_user.id)
    .fetch_one(&*pool)
    .await?;
    
    sqlx::query(
        "INSERT INTO team_members (team_id, user_id, role) 
         VALUES ($1, $2, $3)"
    )
    .bind(team_id)
    .bind(auth_user.id)
    .bind(MemberRole::Owner)
    .execute(&*pool)
    .await?;
    
    let response = TeamResponse {
        id: team.id,
        name: team.name,
        description: team.description,
        owner_id: team.owner_id,
        owner_name: Some(auth_user.username),
        member_count: Some(1),
        created_at: team.created_at,
    };
    
    Ok(ApiResponse::created(response))
}

pub async fn get_my_teams(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
) -> Result<ApiResponse<Vec<TeamResponse>>, AppError> {
    let teams_with_info = sqlx::query_as::<_, TeamWithInfo>(
        "SELECT t.id, t.name, t.description, t.owner_id, t.created_at, t.updated_at,
                u.username as owner_name,
                (SELECT COUNT(*) FROM team_members WHERE team_id = t.id) as member_count
         FROM teams t
         JOIN team_members tm ON t.id = tm.team_id
         JOIN users u ON t.owner_id = u.id
         WHERE tm.user_id = $1
         ORDER BY t.created_at DESC"
    )
    .bind(auth_user.id)
    .fetch_all(&*pool)
    .await?;
    
    let responses: Vec<TeamResponse> = teams_with_info
        .into_iter()
        .map(|team| TeamResponse {
            id: team.id,
            name: team.name,
            description: team.description,
            owner_id: team.owner_id,
            owner_name: Some(team.owner_name),
            member_count: Some(team.member_count),
            created_at: team.created_at,
        })
        .collect();
    
    Ok(ApiResponse::ok(responses))
}

pub async fn get_team(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Path(team_id): Path<Uuid>,
) -> Result<ApiResponse<TeamResponse>, AppError> {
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
    
    let team_with_info = sqlx::query_as::<_, TeamWithInfo>(
        "SELECT t.id, t.name, t.description, t.owner_id, t.created_at, t.updated_at,
                u.username as owner_name,
                (SELECT COUNT(*) FROM team_members WHERE team_id = t.id) as member_count
         FROM teams t
         JOIN users u ON t.owner_id = u.id
         WHERE t.id = $1"
    )
    .bind(team_id)
    .fetch_one(&*pool)
    .await?;
    
    let response = TeamResponse {
        id: team_with_info.id,
        name: team_with_info.name,
        description: team_with_info.description,
        owner_id: team_with_info.owner_id,
        owner_name: Some(team_with_info.owner_name),
        member_count: Some(team_with_info.member_count),
        created_at: team_with_info.created_at,
    };
    
    Ok(ApiResponse::ok(response))
}

pub async fn update_team(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Path(team_id): Path<Uuid>,
    Json(req): Json<UpdateTeamRequest>,
) -> Result<ApiResponse<TeamResponse>, AppError> {
    let member_info = sqlx::query_as::<_, TeamMember>(
        "SELECT id, team_id, user_id, role, joined_at 
         FROM team_members WHERE team_id = $1 AND user_id = $2"
    )
    .bind(team_id)
    .bind(auth_user.id)
    .fetch_optional(&*pool)
    .await?;
    
    let member = member_info.ok_or_else(|| {
        AppError::Forbidden("You are not a member of this team".to_string())
    })?;
    
    if member.role != MemberRole::Owner && member.role != MemberRole::Admin {
        return Err(AppError::Forbidden("Only owners and admins can update team".to_string()));
    }
    
    let team = sqlx::query_as::<_, Team>(
        "SELECT id, name, description, owner_id, created_at, updated_at 
         FROM teams WHERE id = $1"
    )
    .bind(team_id)
    .fetch_one(&*pool)
    .await?;
    
    let new_name = req.name.unwrap_or(team.name);
    let new_description = req.description.or(team.description);
    
    let updated_team = sqlx::query_as::<_, Team>(
        "UPDATE teams SET name = $1, description = $2, updated_at = NOW() 
         WHERE id = $3 
         RETURNING id, name, description, owner_id, created_at, updated_at"
    )
    .bind(&new_name)
    .bind(&new_description)
    .bind(team_id)
    .fetch_one(&*pool)
    .await?;
    
    let response = TeamResponse {
        id: updated_team.id,
        name: updated_team.name,
        description: updated_team.description,
        owner_id: updated_team.owner_id,
        owner_name: None,
        member_count: None,
        created_at: updated_team.created_at,
    };
    
    Ok(ApiResponse::ok(response))
}

pub async fn delete_team(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Path(team_id): Path<Uuid>,
) -> Result<ApiResponse<()>, AppError> {
    let member_info = sqlx::query_as::<_, TeamMember>(
        "SELECT id, team_id, user_id, role, joined_at 
         FROM team_members WHERE team_id = $1 AND user_id = $2"
    )
    .bind(team_id)
    .bind(auth_user.id)
    .fetch_optional(&*pool)
    .await?;
    
    let member = member_info.ok_or_else(|| {
        AppError::Forbidden("You are not a member of this team".to_string())
    })?;
    
    if member.role != MemberRole::Owner {
        return Err(AppError::Forbidden("Only team owner can delete the team".to_string()));
    }
    
    sqlx::query("DELETE FROM shares WHERE log_id IN (SELECT id FROM daily_logs WHERE team_id = $1)")
        .bind(team_id)
        .execute(&*pool)
        .await?;
    
    sqlx::query("DELETE FROM daily_logs WHERE team_id = $1")
        .bind(team_id)
        .execute(&*pool)
        .await?;
    
    sqlx::query("DELETE FROM invites WHERE team_id = $1")
        .bind(team_id)
        .execute(&*pool)
        .await?;
    
    sqlx::query("DELETE FROM team_members WHERE team_id = $1")
        .bind(team_id)
        .execute(&*pool)
        .await?;
    
    sqlx::query("DELETE FROM teams WHERE id = $1")
        .bind(team_id)
        .execute(&*pool)
        .await?;
    
    Ok(ApiResponse::no_content())
}

pub async fn get_team_members(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Path(team_id): Path<Uuid>,
) -> Result<ApiResponse<Vec<TeamMemberResponse>>, AppError> {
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
    
    let members = sqlx::query_as::<_, TeamMemberWithUser>(
        "SELECT tm.id, tm.team_id, tm.user_id, tm.role, tm.joined_at,
                u.username, u.avatar
         FROM team_members tm
         JOIN users u ON tm.user_id = u.id
         WHERE tm.team_id = $1
         ORDER BY tm.joined_at ASC"
    )
    .bind(team_id)
    .fetch_all(&*pool)
    .await?;
    
    let responses: Vec<TeamMemberResponse> = members
        .into_iter()
        .map(|member| TeamMemberResponse {
            id: member.id,
            team_id: member.team_id,
            user_id: member.user_id,
            username: member.username,
            avatar: member.avatar,
            role: member.role,
            joined_at: member.joined_at,
        })
        .collect();
    
    Ok(ApiResponse::ok(responses))
}

pub async fn remove_member(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Path((team_id, user_id)): Path<(Uuid, Uuid)>,
) -> Result<ApiResponse<()>, AppError> {
    let member_info = sqlx::query_as::<_, TeamMember>(
        "SELECT id, team_id, user_id, role, joined_at 
         FROM team_members WHERE team_id = $1 AND user_id = $2"
    )
    .bind(team_id)
    .bind(auth_user.id)
    .fetch_optional(&*pool)
    .await?;
    
    let current_member = member_info.ok_or_else(|| {
        AppError::Forbidden("You are not a member of this team".to_string())
    })?;
    
    let target_member = sqlx::query_as::<_, TeamMember>(
        "SELECT id, team_id, user_id, role, joined_at 
         FROM team_members WHERE team_id = $1 AND user_id = $2"
    )
    .bind(team_id)
    .bind(user_id)
    .fetch_optional(&*pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Member not found".to_string()))?;
    
    if current_member.role != MemberRole::Owner && current_member.role != MemberRole::Admin {
        if auth_user.id != user_id {
            return Err(AppError::Forbidden("Only owners and admins can remove members".to_string()));
        }
    }
    
    if target_member.role == MemberRole::Owner {
        return Err(AppError::Forbidden("Cannot remove team owner".to_string()));
    }
    
    if current_member.role == MemberRole::Admin && target_member.role == MemberRole::Admin {
        return Err(AppError::Forbidden("Admins cannot remove other admins".to_string()));
    }
    
    sqlx::query("DELETE FROM team_members WHERE team_id = $1 AND user_id = $2")
        .bind(team_id)
        .bind(user_id)
        .execute(&*pool)
        .await?;
    
    Ok(ApiResponse::no_content())
}

pub async fn update_member_role(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Path((team_id, user_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateMemberRoleRequest>,
) -> Result<ApiResponse<TeamMemberResponse>, AppError> {
    let member_info = sqlx::query_as::<_, TeamMember>(
        "SELECT id, team_id, user_id, role, joined_at 
         FROM team_members WHERE team_id = $1 AND user_id = $2"
    )
    .bind(team_id)
    .bind(auth_user.id)
    .fetch_optional(&*pool)
    .await?;
    
    let current_member = member_info.ok_or_else(|| {
        AppError::Forbidden("You are not a member of this team".to_string())
    })?;
    
    if current_member.role != MemberRole::Owner {
        return Err(AppError::Forbidden("Only team owner can change member roles".to_string()));
    }
    
    let target_member = sqlx::query_as::<_, TeamMember>(
        "SELECT id, team_id, user_id, role, joined_at 
         FROM team_members WHERE team_id = $1 AND user_id = $2"
    )
    .bind(team_id)
    .bind(user_id)
    .fetch_optional(&*pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Member not found".to_string()))?;
    
    if target_member.role == MemberRole::Owner {
        return Err(AppError::Forbidden("Cannot change owner's role".to_string()));
    }
    
    let updated_member = sqlx::query_as::<_, TeamMember>(
        "UPDATE team_members SET role = $1 WHERE team_id = $2 AND user_id = $3 
         RETURNING id, team_id, user_id, role, joined_at"
    )
    .bind(&req.role)
    .bind(team_id)
    .bind(user_id)
    .fetch_one(&*pool)
    .await?;
    
    let user = sqlx::query_as::<_, User>(
        "SELECT id, email, username, password_hash, avatar, created_at, updated_at 
         FROM users WHERE id = $1"
    )
    .bind(user_id)
    .fetch_one(&*pool)
    .await?;
    
    let response = TeamMemberResponse {
        id: updated_member.id,
        team_id: updated_member.team_id,
        user_id: updated_member.user_id,
        username: user.username,
        avatar: user.avatar,
        role: updated_member.role,
        joined_at: updated_member.joined_at,
    };
    
    Ok(ApiResponse::ok(response))
}

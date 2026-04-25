use axum::{
    extract::{Path, State},
    Json,
};
use chrono::{DateTime, Duration, Utc};
use sqlx::{FromRow, PgPool};
use std::sync::Arc;
use uuid::Uuid;

use crate::middleware::auth::AuthUser;
use crate::models::invite::{CreateInviteRequest, Invite, InviteResponse, InviteStatus, RespondInviteRequest};
use crate::models::team::Team;
use crate::models::team_member::{MemberRole, TeamMember};
use crate::utils::error::AppError;
use crate::utils::response::ApiResponse;

#[derive(Debug, FromRow)]
struct InviteWithNames {
    id: Uuid,
    team_id: Uuid,
    inviter_id: Uuid,
    invitee_email: String,
    status: InviteStatus,
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    team_name: String,
    inviter_name: String,
}

pub async fn create_invite(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Json(req): Json<CreateInviteRequest>,
) -> Result<ApiResponse<InviteResponse>, AppError> {
    let member_info = sqlx::query_as::<_, TeamMember>(
        "SELECT id, team_id, user_id, role, joined_at 
         FROM team_members WHERE team_id = $1 AND user_id = $2"
    )
    .bind(req.team_id)
    .bind(auth_user.id)
    .fetch_optional(&*pool)
    .await?;
    
    let member = member_info.ok_or_else(|| {
        AppError::Forbidden("You are not a member of this team".to_string())
    })?;
    
    if member.role != MemberRole::Owner && member.role != MemberRole::Admin {
        return Err(AppError::Forbidden("Only owners and admins can invite members".to_string()));
    }
    
    let existing_member = sqlx::query(
        "SELECT 1 FROM team_members tm 
         JOIN users u ON tm.user_id = u.id 
         WHERE tm.team_id = $1 AND u.email = $2"
    )
    .bind(req.team_id)
    .bind(&req.invitee_email)
    .fetch_optional(&*pool)
    .await?;
    
    if existing_member.is_some() {
        return Err(AppError::Conflict("User is already a member of this team".to_string()));
    }
    
    let pending_invite = sqlx::query_as::<_, Invite>(
        "SELECT id, team_id, inviter_id, invitee_email, status, created_at, expires_at 
         FROM invites 
         WHERE team_id = $1 AND invitee_email = $2 AND status = $3"
    )
    .bind(req.team_id)
    .bind(&req.invitee_email)
    .bind(InviteStatus::Pending)
    .fetch_optional(&*pool)
    .await?;
    
    if pending_invite.is_some() {
        return Err(AppError::Conflict("There is already a pending invitation for this user".to_string()));
    }
    
    let invite_id = Uuid::new_v4();
    let expires_at = Utc::now() + Duration::days(7);
    
    let invite = sqlx::query_as::<_, Invite>(
        "INSERT INTO invites (id, team_id, inviter_id, invitee_email, status, expires_at) 
         VALUES ($1, $2, $3, $4, $5, $6) 
         RETURNING id, team_id, inviter_id, invitee_email, status, created_at, expires_at"
    )
    .bind(invite_id)
    .bind(req.team_id)
    .bind(auth_user.id)
    .bind(&req.invitee_email)
    .bind(InviteStatus::Pending)
    .bind(expires_at)
    .fetch_one(&*pool)
    .await?;
    
    let team = sqlx::query_as::<_, Team>(
        "SELECT id, name, description, owner_id, created_at, updated_at 
         FROM teams WHERE id = $1"
    )
    .bind(req.team_id)
    .fetch_one(&*pool)
    .await?;
    
    let response = InviteResponse {
        id: invite.id,
        team_id: invite.team_id,
        team_name: team.name,
        inviter_id: invite.inviter_id,
        inviter_name: auth_user.username,
        invitee_email: invite.invitee_email,
        status: invite.status,
        created_at: invite.created_at,
        expires_at: invite.expires_at,
    };
    
    Ok(ApiResponse::created(response))
}

pub async fn get_my_invites(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
) -> Result<ApiResponse<Vec<InviteResponse>>, AppError> {
    let invites = sqlx::query_as::<_, InviteWithNames>(
        "SELECT i.id, i.team_id, i.inviter_id, i.invitee_email, i.status, i.created_at, i.expires_at,
                t.name as team_name,
                u.username as inviter_name
         FROM invites i
         JOIN teams t ON i.team_id = t.id
         JOIN users u ON i.inviter_id = u.id
         WHERE i.invitee_email = $1 AND i.status = $2
         ORDER BY i.created_at DESC"
    )
    .bind(&auth_user.email)
    .bind(InviteStatus::Pending)
    .fetch_all(&*pool)
    .await?;
    
    let responses: Vec<InviteResponse> = invites
        .into_iter()
        .map(|invite| InviteResponse {
            id: invite.id,
            team_id: invite.team_id,
            team_name: invite.team_name,
            inviter_id: invite.inviter_id,
            inviter_name: invite.inviter_name,
            invitee_email: invite.invitee_email,
            status: invite.status,
            created_at: invite.created_at,
            expires_at: invite.expires_at,
        })
        .collect();
    
    Ok(ApiResponse::ok(responses))
}

pub async fn get_sent_invites(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Path(team_id): Path<Uuid>,
) -> Result<ApiResponse<Vec<InviteResponse>>, AppError> {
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
        return Err(AppError::Forbidden("Only owners and admins can view invites".to_string()));
    }
    
    let invites = sqlx::query_as::<_, InviteWithNames>(
        "SELECT i.id, i.team_id, i.inviter_id, i.invitee_email, i.status, i.created_at, i.expires_at,
                t.name as team_name,
                u.username as inviter_name
         FROM invites i
         JOIN teams t ON i.team_id = t.id
         JOIN users u ON i.inviter_id = u.id
         WHERE i.team_id = $1 AND i.status = $2
         ORDER BY i.created_at DESC"
    )
    .bind(team_id)
    .bind(InviteStatus::Pending)
    .fetch_all(&*pool)
    .await?;
    
    let responses: Vec<InviteResponse> = invites
        .into_iter()
        .map(|invite| InviteResponse {
            id: invite.id,
            team_id: invite.team_id,
            team_name: invite.team_name,
            inviter_id: invite.inviter_id,
            inviter_name: invite.inviter_name,
            invitee_email: invite.invitee_email,
            status: invite.status,
            created_at: invite.created_at,
            expires_at: invite.expires_at,
        })
        .collect();
    
    Ok(ApiResponse::ok(responses))
}

pub async fn respond_invite(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Path(invite_id): Path<Uuid>,
    Json(req): Json<RespondInviteRequest>,
) -> Result<ApiResponse<()>, AppError> {
    let invite = sqlx::query_as::<_, Invite>(
        "SELECT id, team_id, inviter_id, invitee_email, status, created_at, expires_at 
         FROM invites WHERE id = $1"
    )
    .bind(invite_id)
    .fetch_optional(&*pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Invite not found".to_string()))?;
    
    if invite.invitee_email != auth_user.email {
        return Err(AppError::Forbidden("This invite is not for you".to_string()));
    }
    
    if invite.status != InviteStatus::Pending {
        return Err(AppError::Conflict("This invite has already been responded to".to_string()));
    }
    
    if Utc::now() > invite.expires_at {
        sqlx::query(
            "UPDATE invites SET status = $1 WHERE id = $2"
        )
        .bind(InviteStatus::Expired)
        .bind(invite_id)
        .execute(&*pool)
        .await?;
        
        return Err(AppError::Forbidden("This invite has expired".to_string()));
    }
    
    let new_status = if req.accept {
        InviteStatus::Accepted
    } else {
        InviteStatus::Rejected
    };
    
    let mut tx = pool.begin().await?;
    
    sqlx::query(
        "UPDATE invites SET status = $1 WHERE id = $2"
    )
    .bind(&new_status)
    .bind(invite_id)
    .execute(&mut *tx)
    .await?;
    
    if req.accept {
        let existing_member = sqlx::query(
            "SELECT 1 FROM team_members WHERE team_id = $1 AND user_id = $2"
        )
        .bind(invite.team_id)
        .bind(auth_user.id)
        .fetch_optional(&mut *tx)
        .await?;
        
        if existing_member.is_none() {
            sqlx::query(
                "INSERT INTO team_members (team_id, user_id, role) 
                 VALUES ($1, $2, $3)"
            )
            .bind(invite.team_id)
            .bind(auth_user.id)
            .bind(MemberRole::Member)
            .execute(&mut *tx)
            .await?;
        }
    }
    
    tx.commit().await?;
    
    Ok(ApiResponse::no_content())
}

pub async fn cancel_invite(
    auth_user: AuthUser,
    State(pool): State<Arc<PgPool>>,
    Path(invite_id): Path<Uuid>,
) -> Result<ApiResponse<()>, AppError> {
    let invite = sqlx::query_as::<_, Invite>(
        "SELECT id, team_id, inviter_id, invitee_email, status, created_at, expires_at 
         FROM invites WHERE id = $1"
    )
    .bind(invite_id)
    .fetch_optional(&*pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Invite not found".to_string()))?;
    
    if invite.status != InviteStatus::Pending {
        return Err(AppError::Conflict("Cannot cancel a non-pending invite".to_string()));
    }
    
    let member_info = sqlx::query_as::<_, TeamMember>(
        "SELECT id, team_id, user_id, role, joined_at 
         FROM team_members WHERE team_id = $1 AND user_id = $2"
    )
    .bind(invite.team_id)
    .bind(auth_user.id)
    .fetch_optional(&*pool)
    .await?;
    
    let member = member_info.ok_or_else(|| {
        AppError::Forbidden("You are not a member of this team".to_string())
    })?;
    
    if member.role != MemberRole::Owner && member.role != MemberRole::Admin {
        if invite.inviter_id != auth_user.id {
            return Err(AppError::Forbidden("Only the inviter or team admins can cancel this invite".to_string()));
        }
    }
    
    sqlx::query("DELETE FROM invites WHERE id = $1")
        .bind(invite_id)
        .execute(&*pool)
        .await?;
    
    Ok(ApiResponse::no_content())
}

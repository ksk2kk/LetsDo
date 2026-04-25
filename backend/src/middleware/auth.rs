use axum::{
    async_trait,
    extract::{FromRequestParts, FromRef},
    http::request::Parts,
    RequestPartsExt,
};
use axum_extra::headers::{authorization::Bearer, Authorization};
use axum_extra::TypedHeader;
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

use crate::models::user::User;
use crate::utils::config::Config;
use crate::utils::error::AppError;
use crate::utils::jwt::verify_token;

pub struct AuthUser {
    pub id: Uuid,
    pub email: String,
    pub username: String,
}

#[async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
    Arc<PgPool>: FromRef<S>,
    Arc<Config>: FromRef<S>,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let TypedHeader(Authorization(bearer)) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|_| AppError::Unauthorized("Missing or invalid authorization header".to_string()))?;
        
        let config = Arc::<Config>::from_ref(state);
        let claims = verify_token(bearer.token(), &config)?;
        
        let pool = Arc::<PgPool>::from_ref(state);
        let user = sqlx::query_as::<_, User>(
            "SELECT id, email, username, password_hash, avatar, created_at, updated_at 
             FROM users WHERE id = $1"
        )
        .bind(claims.sub)
        .fetch_optional(&*pool)
        .await?;
        
        match user {
            Some(user) => Ok(AuthUser {
                id: user.id,
                email: user.email,
                username: user.username,
            }),
            None => Err(AppError::Unauthorized("User not found".to_string())),
        }
    }
}

pub struct OptionalAuthUser {
    pub user: Option<AuthUser>,
}

#[async_trait]
impl<S> FromRequestParts<S> for OptionalAuthUser
where
    S: Send + Sync,
    Arc<PgPool>: FromRef<S>,
    Arc<Config>: FromRef<S>,
{
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let result = AuthUser::from_request_parts(parts, state).await;
        Ok(OptionalAuthUser {
            user: result.ok(),
        })
    }
}

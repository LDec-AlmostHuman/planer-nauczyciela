//! `CurrentUser` extractor: resolves the session cookie to a user (401 when missing).

use crate::auth::session::{hash_token, token_from_header};
use crate::error::ApiError;
use crate::state::AppState;
use axum::extract::FromRequestParts;
use axum::http::header::COOKIE;
use axum::http::request::Parts;
use domain::{Role, User};
use uuid::Uuid;

/// The logged-in user plus the hash of the session token.
#[derive(Debug, Clone)]
pub struct CurrentUser {
    /// The user.
    pub user: User,
    /// Hash of the session token of this request.
    pub token_hash: Vec<u8>,
}

impl CurrentUser {
    /// School of the user; super admins have none.
    pub fn school_id(&self) -> Option<Uuid> {
        self.user.school_id
    }

    /// Require a school admin; returns the school id.
    pub fn require_school_admin(&self) -> Result<Uuid, ApiError> {
        match (self.user.role, self.user.school_id) {
            (Role::SchoolAdmin, Some(id)) => Ok(id),
            _ => Err(ApiError::FORBIDDEN),
        }
    }
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        if let Some(cu) = parts.extensions.get::<CurrentUser>() {
            return Ok(cu.clone());
        }
        let header = parts
            .headers
            .get(COOKIE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        let token = token_from_header(header).ok_or(ApiError::UNAUTHORIZED)?;
        let token_hash = hash_token(token);
        let mut tx = db::system_tx(&state.db).await?;
        let user_id = db::sessions::user_for(&mut tx, &token_hash)
            .await?
            .ok_or(ApiError::UNAUTHORIZED)?;
        let (user, _) = db::users::get_with_hash(&mut tx, user_id)
            .await?
            .ok_or(ApiError::UNAUTHORIZED)?;
        tx.commit().await?;
        let cu = CurrentUser { user, token_hash };
        parts.extensions.insert(cu.clone());
        Ok(cu)
    }
}

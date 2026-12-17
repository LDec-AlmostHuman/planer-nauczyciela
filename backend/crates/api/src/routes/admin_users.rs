//! School admin: list and create accounts (gated - needs an active licence).

use crate::auth::{CurrentUser, password};
use crate::error::{ApiError, ApiResult};
use crate::gate::school_status;
use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use domain::{Role, User};
use licence::LicenceHolder;
use serde::{Deserialize, Serialize};
use serde_json::json;

/// Users of the admin's school.
pub async fn list(State(state): State<AppState>, cu: CurrentUser) -> ApiResult<Json<Vec<User>>> {
    let school_id = cu.require_school_admin()?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let users = db::users::list_for_school(&mut tx, school_id).await?;
    tx.commit().await?;
    Ok(Json(users))
}

/// New account request.
#[derive(Deserialize)]
pub struct CreateReq {
    email: String,
    full_name: String,
    role: Role,
}

/// Created account with a one-time temporary password.
#[derive(Serialize)]
pub struct CreateResp {
    user: User,
    temporary_password: String,
}

/// Create a teacher or school admin. The teacher limit comes from the active licence.
pub async fn create(
    State(state): State<AppState>,
    cu: CurrentUser,
    Json(req): Json<CreateReq>,
) -> ApiResult<Json<CreateResp>> {
    let school_id = cu.require_school_admin()?;
    if req.role == Role::SuperAdmin {
        return Err(ApiError::FORBIDDEN);
    }
    let email = req.email.trim().to_lowercase();
    let full_name = req.full_name.trim();
    if !email.contains('@') || full_name.is_empty() {
        return Err(ApiError::bad("invalid_user"));
    }
    let (view, licences) = school_status(&state, school_id).await?;
    let covering: Vec<_> = licences.iter().filter(|l| l.covers(view.today)).collect();
    let unlimited = covering.iter().any(|l| l.max_teachers == 0);
    let limit = covering
        .iter()
        .map(|l| i64::from(l.max_teachers))
        .max()
        .unwrap_or(0);
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    // Phase 24 E: on an individual teacher licence every account is a teacher and an admin, and
    // the limit counts them all (two: e.g. a couple who both teach).
    let individual = view.holder == LicenceHolder::Teacher;
    let role = if individual {
        Role::SchoolAdmin
    } else {
        req.role
    };
    let counted = if individual {
        Some(db::users::count_users(&mut tx, school_id).await?)
    } else if role == Role::Teacher {
        Some(db::users::count_teachers(&mut tx, school_id).await?)
    } else {
        None
    };
    if !unlimited && counted.is_some_and(|n| n >= limit) {
        return Err(ApiError::bad("teacher_limit_reached"));
    }
    let temporary_password = password::temporary();
    let hash = password::hash(&temporary_password).ok_or(ApiError::INTERNAL)?;
    let new = db::users::NewUser {
        school_id: Some(school_id),
        email: &email,
        full_name,
        role,
        password_hash: &hash,
        must_change_password: true,
    };
    let user = db::users::create(&mut tx, &new)
        .await
        .map_err(|e| match e {
            db::DbError::Sqlx(db::SqlxError::Database(d)) if d.is_unique_violation() => {
                ApiError::bad("email_taken")
            }
            other => other.into(),
        })?;
    let detail = json!({ "user_id": user.id, "role": user.role });
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "user_created",
        detail,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(CreateResp {
        user,
        temporary_password,
    }))
}

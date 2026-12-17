//! Class roster API (Phase 12, COMPLIANCE-REVIEW: CR-01): only the class's own teacher, only with
//! the roster flag on. Nothing here is ever passed to the generation code; the teacher may copy
//! anonymous counts into the class profile.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::{load_owned, school_of};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use domain::roster::{RosterCounts, Student, StudentInput, counts};
use serde_json::{Value, json};
use uuid::Uuid;

/// Flag on and the class is the user's own.
async fn guard(state: &AppState, cu: &CurrentUser, class_id: Uuid) -> ApiResult<Uuid> {
    if !state.config.roster {
        return Err(ApiError::bad("feature_disabled"));
    }
    load_owned(state, cu, class_id).await?;
    school_of(cu)
}

async fn students(state: &AppState, school_id: Uuid, class_id: Uuid) -> ApiResult<Vec<Student>> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let out = db::roster::list(&mut tx, class_id).await?;
    tx.commit().await?;
    Ok(out)
}

/// The list.
pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<Student>>> {
    let school_id = guard(&state, &cu, id).await?;
    Ok(Json(students(&state, school_id, id).await?))
}

/// Add a student (max 40 per class).
pub async fn add(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(s): Json<StudentInput>,
) -> ApiResult<Json<Vec<Student>>> {
    let school_id = guard(&state, &cu, id).await?;
    if !s.valid() || students(&state, school_id, id).await?.len() >= 40 {
        return Err(ApiError::bad("invalid_student"));
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::roster::add(&mut tx, school_id, id, &s).await?;
    tx.commit().await?;
    Ok(Json(students(&state, school_id, id).await?))
}

/// Change a student.
pub async fn update(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, sid)): Path<(Uuid, Uuid)>,
    Json(s): Json<StudentInput>,
) -> ApiResult<Json<Vec<Student>>> {
    let school_id = guard(&state, &cu, id).await?;
    if !s.valid() {
        return Err(ApiError::bad("invalid_student"));
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    if !db::roster::update(&mut tx, id, sid, &s).await? {
        return Err(ApiError::NOT_FOUND);
    }
    tx.commit().await?;
    Ok(Json(students(&state, school_id, id).await?))
}

/// Remove a student.
pub async fn delete(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, sid)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<Vec<Student>>> {
    let school_id = guard(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    if !db::roster::delete(&mut tx, id, sid).await? {
        return Err(ApiError::NOT_FOUND);
    }
    tx.commit().await?;
    Ok(Json(students(&state, school_id, id).await?))
}

/// Remove the whole list (audited).
pub async fn clear(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let school_id = guard(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let n = db::roster::clear(&mut tx, id).await?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "roster_cleared",
        json!({ "class_id": id, "students": n }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true, "removed": n })))
}

/// Anonymous counts for the class profile (no names, no notes).
pub async fn profile(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<RosterCounts>> {
    let school_id = guard(&state, &cu, id).await?;
    Ok(Json(counts(&students(&state, school_id, id).await?)))
}

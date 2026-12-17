//! School grading rules (Phase 12, COMPLIANCE-REVIEW: CR-02): teachers read the scale, the school
//! admin saves it; templates are only a starting point. No AI in grading.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::school_of;
use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use domain::grading::{Scale, templates as all_templates};
use serde_json::json;

/// Grading flag on (it needs the roster as well).
pub fn enabled(state: &AppState) -> ApiResult<()> {
    if state.config.grading && state.config.roster {
        Ok(())
    } else {
        Err(ApiError::bad("feature_disabled"))
    }
}

/// The school's scale (`null` when none).
pub async fn get(State(state): State<AppState>, cu: CurrentUser) -> ApiResult<Json<Option<Scale>>> {
    enabled(&state)?;
    let school_id = school_of(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let s = db::grading::scale(&mut tx, school_id).await?;
    tx.commit().await?;
    Ok(Json(s))
}

/// Save the school's scale (school admin).
pub async fn put(
    State(state): State<AppState>,
    cu: CurrentUser,
    Json(s): Json<Scale>,
) -> ApiResult<Json<Scale>> {
    enabled(&state)?;
    let school_id = cu.require_school_admin()?;
    if !s.valid() {
        return Err(ApiError::bad("invalid_scale"));
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::grading::set_scale(&mut tx, school_id, &s).await?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "grading_scale_saved",
        json!({ "name": s.name }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(s))
}

/// Example scales.
pub async fn templates(
    State(state): State<AppState>,
    _cu: CurrentUser,
) -> ApiResult<Json<Vec<Scale>>> {
    enabled(&state)?;
    Ok(Json(all_templates()))
}

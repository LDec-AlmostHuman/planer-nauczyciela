//! Assessments of a class (Phase 12, COMPLIANCE-REVIEW: CR-02): list, create, change, delete.
//! Results and the import from a studio quiz are in `assessment_results`. No AI in grading.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::{load_owned, school_of};
use crate::routes::grading::enabled;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use db::grading::Assessment;
use domain::grading::Scale;
use domain::grading::entry::{AssessmentInput, Computed, EntryInput, compute};
use serde::Serialize;
use uuid::Uuid;

/// Entry with its computed result.
#[derive(Serialize)]
pub struct EntryView {
    #[serde(flatten)]
    entry: EntryInput,
    #[serde(flatten)]
    computed: Computed,
}

/// Assessment with entries.
#[derive(Serialize)]
pub struct AssessmentView {
    #[serde(flatten)]
    assessment: Assessment,
    entries: Vec<EntryView>,
}

/// Flag on, own class; returns the school.
pub async fn guard(state: &AppState, cu: &CurrentUser, class_id: Uuid) -> ApiResult<Uuid> {
    enabled(state)?;
    load_owned(state, cu, class_id).await?;
    school_of(cu)
}

/// Full view of one assessment.
pub async fn view(
    tx: &mut db::Tx,
    a: Assessment,
    scale: Option<&Scale>,
) -> ApiResult<AssessmentView> {
    let entries = db::grading_entries::list(tx, a.id).await?;
    let entries = entries
        .into_iter()
        .map(|e| EntryView {
            computed: compute(&a.input, &e, scale),
            entry: e,
        })
        .collect();
    Ok(AssessmentView {
        assessment: a,
        entries,
    })
}

/// Assessments of an own class with entries.
pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<AssessmentView>>> {
    let school_id = guard(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let scale = db::grading::scale(&mut tx, school_id).await?;
    let mut out = Vec::new();
    for a in db::grading::list(&mut tx, id).await? {
        out.push(view(&mut tx, a, scale.as_ref()).await?);
    }
    tx.commit().await?;
    Ok(Json(out))
}

pub async fn insert(
    state: &AppState,
    school_id: Uuid,
    class_id: Uuid,
    a: &AssessmentInput,
    design_id: Option<Uuid>,
) -> ApiResult<AssessmentView> {
    if !a.valid() {
        return Err(ApiError::bad("invalid_assessment"));
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let scale = db::grading::scale(&mut tx, school_id).await?;
    if a.kind == "grade" && scale.is_none() {
        return Err(ApiError::bad("no_scale"));
    }
    let id = db::grading::create(&mut tx, school_id, class_id, a, design_id).await?;
    let stored = db::grading::get(&mut tx, id)
        .await?
        .ok_or(ApiError::INTERNAL)?;
    let v = view(&mut tx, stored, scale.as_ref()).await?;
    tx.commit().await?;
    Ok(v)
}

/// Create an assessment.
pub async fn create(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(a): Json<AssessmentInput>,
) -> ApiResult<Json<AssessmentView>> {
    let school_id = guard(&state, &cu, id).await?;
    Ok(Json(insert(&state, school_id, id, &a, None).await?))
}

/// An assessment of an own class.
pub async fn own(state: &AppState, cu: &CurrentUser, aid: Uuid) -> ApiResult<(Uuid, Assessment)> {
    enabled(state)?;
    let school_id = school_of(cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let a = db::grading::get(&mut tx, aid)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    load_owned(state, cu, a.class_id).await?;
    Ok((school_id, a))
}

/// Change an assessment (its kind stays).
pub async fn update(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(aid): Path<Uuid>,
    Json(mut a): Json<AssessmentInput>,
) -> ApiResult<Json<AssessmentView>> {
    let (school_id, old) = own(&state, &cu, aid).await?;
    a.kind = old.input.kind;
    if !a.valid() {
        return Err(ApiError::bad("invalid_assessment"));
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::grading::update(&mut tx, aid, &a).await?;
    let scale = db::grading::scale(&mut tx, school_id).await?;
    let stored = db::grading::get(&mut tx, aid)
        .await?
        .ok_or(ApiError::INTERNAL)?;
    let v = view(&mut tx, stored, scale.as_ref()).await?;
    tx.commit().await?;
    Ok(Json(v))
}

/// Delete an assessment.
pub async fn delete(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(aid): Path<Uuid>,
) -> ApiResult<Json<serde_json::Value>> {
    let (school_id, _) = own(&state, &cu, aid).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::grading::delete(&mut tx, aid).await?;
    tx.commit().await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

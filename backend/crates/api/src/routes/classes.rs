//! Classes CRUD and computed schedule (gated - needs an active licence).

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::{load_owned, load_readable, school_of, validate};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use calendar::Schedule;
use domain::{ClassData, ClassInput, ClassSummary};
use serde_json::{Value, json};
use uuid::Uuid;

/// Summary with counts computed from the stored calendar.
pub fn summary(c: &ClassData) -> ClassSummary {
    let s = calendar::compute(&c.input.calendar).ok();
    ClassSummary {
        id: c.id,
        name: c.input.name.clone(),
        subject: c.input.subject.clone(),
        subject_name: c.input.subject_name.clone(),
        profile: c.input.profile.clone(),
        school_type: c.input.school_type.clone(),
        grade: c.input.grade,
        school_year: c.input.school_year.clone(),
        teacher_name: c.teacher_name.clone(),
        total_slots: s.as_ref().map_or(0, |s| s.total_slots),
        teaching_periods: s.as_ref().map_or(0, |s| s.teaching_periods),
        archived: c.archived,
        school_name: c.input.school_name.clone(),
    }
}

/// Classes visible to the user (own, and all of the school for a school admin - `sees_school`).
pub async fn visible(state: &AppState, cu: &CurrentUser) -> ApiResult<Vec<ClassData>> {
    let school_id = school_of(cu)?;
    let teacher =
        (!crate::routes::class_access::sees_school(state, cu).await?).then_some(cu.user.id);
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let list = db::classes::list(&mut tx, school_id, teacher).await?;
    tx.commit().await?;
    Ok(list)
}

/// List classes.
pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
) -> ApiResult<Json<Vec<ClassSummary>>> {
    Ok(Json(
        visible(&state, &cu).await?.iter().map(summary).collect(),
    ))
}

/// Create a class owned by the current user.
pub async fn create(
    State(state): State<AppState>,
    cu: CurrentUser,
    Json(input): Json<ClassInput>,
) -> ApiResult<Json<ClassData>> {
    let school_id = school_of(&cu)?;
    validate(&input)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let id = db::classes::create(&mut tx, school_id, cu.user.id, &input).await?;
    let detail = json!({ "class_id": id });
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "class_created",
        detail,
    )
    .await?;
    let class = db::classes::get(&mut tx, id)
        .await?
        .ok_or(ApiError::INTERNAL)?;
    tx.commit().await?;
    Ok(Json(class))
}

/// Get one class.
pub async fn get(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ClassData>> {
    Ok(Json(load_readable(&state, &cu, id).await?))
}

/// Update a class (owner only).
pub async fn update(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ClassInput>,
) -> ApiResult<Json<ClassData>> {
    let before = load_owned(&state, &cu, id).await?;
    validate(&input)?;
    let school_id = school_of(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::classes::update(&mut tx, id, &input).await?;
    // Phase 22: a new timetable lays the plan's lessons on its dates (a plan made without one
    // gets them now); before, the stored dates stayed until the next plan move.
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "class_updated",
        json!({ "class_id": id }),
    )
    .await?;
    let class = db::classes::get(&mut tx, id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    if before.input.calendar != class.input.calendar
        && let Some(p) = db::programmes::by_class(&mut tx, id).await?
        && p.status == "lessons_ready"
    {
        crate::routes::plan_access::relay(&mut tx, &p, &class).await?;
    }
    tx.commit().await?;
    Ok(Json(class))
}

/// Delete a class (owner only).
pub async fn delete(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    load_owned(&state, &cu, id).await?;
    let school_id = school_of(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::classes::delete(&mut tx, id).await?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "class_deleted",
        json!({ "class_id": id }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

/// Computed schedule of a class.
pub async fn schedule(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Schedule>> {
    let class = load_readable(&state, &cu, id).await?;
    Ok(Json(calendar::compute(&class.input.calendar)?))
}

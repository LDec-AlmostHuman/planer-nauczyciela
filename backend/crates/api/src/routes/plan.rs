//! Year plan 2.0 endpoints (Phase 10): plan state, reserve and lesson status. Moves of lessons
//! (postpone, repeat, remove, restore a slot) are in `plan_moves`.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::plan_access::{PlanState, check_reserve, own_lesson, reserve_max_of, state_of};
use crate::routes::programme_access::{ProgrammeView, owned, plan_total, readable, view};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use db::lessons::Lesson;
use serde::Deserialize;
use uuid::Uuid;

/// Plan state of a programme the user can read.
pub async fn get(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PlanState>> {
    let (p, class) = readable(&state, &cu, id).await?;
    Ok(Json(state_of(&state, &p, &class).await?))
}

/// Reserve request.
#[derive(Deserialize)]
pub struct ReserveReq {
    reserve: u32,
}

/// Change the reserve before the outline is approved; the outline is rescaled to the new length.
pub async fn set_reserve(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<ReserveReq>,
) -> ApiResult<Json<ProgrammeView>> {
    let (mut p, class) = owned(&state, &cu, id).await?;
    if p.status != "outline_ready" {
        return Err(ApiError::bad("programme_busy"));
    }
    check_reserve(req.reserve, reserve_max_of(&p, plan_total(&class, &p)?.0))?;
    p.reserve = req.reserve as i32;
    let schedule = calendar::compute(&class.input.calendar)?;
    let (ctx, _) = crate::generation::context::plan_context(&class, &schedule, &p);
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    db::programmes::set_reserve(&mut tx, id, p.reserve).await?;
    if let Some(mut outline) = p.outline.clone() {
        let counts: Vec<u32> = outline.units.iter().map(|u| u.lessons).collect();
        let scaled = domain::plan::scale::rescale(&counts, ctx.total());
        outline.units.truncate(scaled.len());
        for (u, n) in outline.units.iter_mut().zip(scaled) {
            u.lessons = n;
        }
        domain::generation::assign_ranges(&mut outline.units, &ctx);
        db::programmes::set_outline(&mut tx, id, &outline, "outline_ready").await?;
    }
    let p = db::programmes::get(&mut tx, id)
        .await?
        .ok_or(ApiError::INTERNAL)?;
    tx.commit().await?;
    Ok(Json(view(&state, p, &class).await?))
}

/// Status request.
#[derive(Deserialize)]
pub struct StatusReq {
    status: String,
    #[serde(default)]
    note: Option<String>,
}

/// Mark a lesson planned / done / needing a return.
pub async fn set_status(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<StatusReq>,
) -> ApiResult<Json<Lesson>> {
    let note = req.note.as_deref().map(str::trim).filter(|n| !n.is_empty());
    if !matches!(req.status.as_str(), "planned" | "done" | "revisit")
        || note.is_some_and(|n| n.chars().count() > 500)
    {
        return Err(ApiError::bad("invalid_lesson"));
    }
    let (_, _, _, p, _) = own_lesson(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    db::lesson_plan::set_status(&mut tx, id, &req.status, note).await?;
    let lesson = db::lessons::get(&mut tx, id)
        .await?
        .ok_or(ApiError::INTERNAL)?;
    tx.commit().await?;
    Ok(Json(lesson))
}

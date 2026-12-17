//! Shared helpers for programme routes.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::{load_owned, load_readable};
use crate::state::AppState;
use db::programmes::Programme;
use serde::Serialize;
use uuid::Uuid;

/// Programme with jobs and the class's lesson total.
#[derive(Serialize)]
pub struct ProgrammeView {
    #[serde(flatten)]
    programme: Programme,
    jobs: Vec<db::jobs::Job>,
    total_slots: u32,
    /// Phase 22: the class has a timetable - lessons have dates (else numbers and hours only).
    dated: bool,
    /// 2026-12-11: the largest reserve the outline editor may set (`plan_access::reserve_max`).
    reserve_max: u32,
}

/// The programme with its jobs and (Phase 21) the lessons of its semester in the class calendar.
pub async fn view(
    state: &AppState,
    p: Programme,
    class: &domain::ClassData,
) -> ApiResult<ProgrammeView> {
    let (total_slots, dated) = plan_total(class, &p)?;
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    let jobs = db::jobs::list(&mut tx, p.id).await?;
    tx.commit().await?;
    Ok(ProgrammeView {
        reserve_max: crate::routes::plan_access::reserve_max_of(&p, total_slots),
        programme: p,
        jobs,
        total_slots,
        dated,
    })
}

/// Phase 22: the plan's lessons - the calendar's in its semester, or the hours of a class without
/// a timetable - and whether they have dates.
pub fn plan_total(c: &domain::ClassData, p: &Programme) -> ApiResult<(u32, bool)> {
    let s = crate::routes::plan_access::slots_of(c, p, &p.lost_slots)?;
    Ok((u32::try_from(s.total).unwrap_or(u32::MAX), s.dated))
}

/// Lesson slots of the class calendar in the plan's semester (Phase 21; `year` = all of them).
pub fn total(c: &domain::ClassData, semester: &str) -> ApiResult<u32> {
    let schedule = calendar::compute(&c.input.calendar)?;
    let window = domain::plan::semester::window(&c.input.calendar, semester);
    let slots = domain::plan::semester::in_window(domain::plan::all_slots(&schedule), window);
    Ok(u32::try_from(slots.len()).unwrap_or(u32::MAX))
}

/// Lessons for a new year plan: a class saved without its timetable (Phase 21) is asked for it
/// here, where the plan needs it, with the message the class form gave before.
pub fn lessons(c: &domain::ClassData, semester: &str) -> ApiResult<u32> {
    match total(c, semester)? {
        0 => Err(ApiError::bad("calendar_no_lessons")),
        n => Ok(n),
    }
}

/// Load a programme the user owns (via its class).
pub async fn owned(
    state: &AppState,
    cu: &CurrentUser,
    id: Uuid,
) -> ApiResult<(Programme, domain::ClassData)> {
    let school_id = cu.school_id().ok_or(ApiError::FORBIDDEN)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let p = db::programmes::get(&mut tx, id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    let class = load_owned(state, cu, p.class_id).await?;
    Ok((p, class))
}

/// Load a programme the user can read (via its class).
pub async fn readable(
    state: &AppState,
    cu: &CurrentUser,
    id: Uuid,
) -> ApiResult<(Programme, domain::ClassData)> {
    let school_id = cu.school_id().ok_or(ApiError::FORBIDDEN)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let p = db::programmes::get(&mut tx, id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    let class = load_readable(state, cu, p.class_id).await?;
    Ok((p, class))
}

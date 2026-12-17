//! Year plan 2.0 helpers (Phase 10): the plan summary, reflow of lesson dates over the available
//! slots, and the guards that keep lessons that already took place where they were.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::programme_access::owned;
use crate::state::AppState;
use db::lessons::Lesson;
use db::programmes::Programme;
use domain::ClassData;
use domain::plan::reflow::{place, unit_ranges};
use domain::plan::slots::{Slots, lay};
use domain::plan::{LostSlot, PlanSlot};
use serde::Serialize;
use uuid::Uuid;

/// Plan summary.
#[derive(Serialize)]
pub struct Plan {
    /// Lesson slots in the calendar (Phase 22: the hours of a class without a timetable).
    pub slots: usize,
    /// Lessons in the plan.
    pub lessons: usize,
    /// Free slots (reserve left).
    pub free: usize,
    /// Slots where the lesson did not take place.
    pub lost: Vec<LostSlot>,
    /// Phase 22: the lessons have dates (the class has a timetable).
    pub dated: bool,
    /// Phase 22: lessons the calendar has no room for (left without a date).
    pub beyond: usize,
}

/// Plan with its lessons.
#[derive(Serialize)]
pub struct PlanState {
    /// Summary.
    pub plan: Plan,
    /// Lessons in order.
    pub lessons: Vec<Lesson>,
}

/// Reserve must stay between 0 and `reserve_max`.
pub fn check_reserve(reserve: u32, max: u32) -> ApiResult<()> {
    if reserve > max {
        Err(ApiError::bad("invalid_reserve"))
    } else {
        Ok(())
    }
}

/// The largest reserve a plan may keep: a quarter of its slots (Phase 10). A plan made from the
/// teacher's hours ("Łączna liczba godzin", Phase 21) keeps the rest of the semester free, so its
/// reserve may be anything that leaves one lesson - as the hours themselves may be 1 to the
/// slots. 2026-12-11: before, the hours form stored such a reserve unchecked and the outline
/// editor then refused it ("od 0 do {quarter}"), so the hours could no longer be changed there.
pub fn reserve_max(from_hours: bool, slots: u32) -> u32 {
    if from_hours {
        slots.saturating_sub(1)
    } else {
        slots / 4
    }
}

/// `reserve_max` of a programme: made from hours when it has the teacher's scope.
pub fn reserve_max_of(p: &Programme, slots: u32) -> u32 {
    reserve_max(!p.brief.scope.is_empty(), slots)
}

/// Slots of a programme in its semester (Phase 21), with `lost` in place of its lost slots.
/// Phase 22: without lessons in the calendar, the programme's hours as numbered slots.
pub fn slots_of(class: &ClassData, p: &Programme, lost: &[LostSlot]) -> ApiResult<Slots> {
    let schedule = calendar::compute(&class.input.calendar)?;
    Ok(domain::plan::slots::of(
        &class.input.calendar,
        &schedule,
        &p.semester,
        lost,
        p.hours.and_then(|h| u32::try_from(h).ok()),
    ))
}

/// Summary for a programme with its lessons.
pub fn summary(class: &ClassData, p: &Programme, lessons: &[Lesson]) -> ApiResult<Plan> {
    let s = slots_of(class, p, &p.lost_slots)?;
    Ok(Plan {
        slots: s.total,
        lessons: lessons.len(),
        free: s.avail.len().saturating_sub(lessons.len()),
        lost: p.lost_slots.clone(),
        dated: s.dated,
        beyond: if s.dated {
            lessons.iter().filter(|l| l.date.is_none()).count()
        } else {
            0
        },
    })
}

/// Phase 22: postponing or restoring a slot needs the plan's dates.
pub fn dated(s: &Slots) -> ApiResult<()> {
    if s.dated {
        Ok(())
    } else {
        Err(ApiError::bad("plan_no_dates"))
    }
}

/// Current state of a programme's plan.
pub async fn state_of(state: &AppState, p: &Programme, class: &ClassData) -> ApiResult<PlanState> {
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    let p = db::programmes::get(&mut tx, p.id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let lessons = db::lessons::list(&mut tx, p.id).await?;
    tx.commit().await?;
    Ok(PlanState {
        plan: summary(class, &p, &lessons)?,
        lessons,
    })
}

/// Lay the lessons on the available slots again and update dates and unit ranges (a plan move:
/// refused when the lessons do not fit).
pub async fn reflow(
    tx: &mut db::Tx,
    p: &Programme,
    class: &ClassData,
    lost: &[LostSlot],
) -> ApiResult<()> {
    let avail = slots_of(class, p, lost)?.avail;
    let lessons = db::lessons::list(tx, p.id).await?;
    let placed = place(lessons.len(), &avail).ok_or(ApiError::bad("no_reserve"))?;
    write(tx, p, &lessons, &placed, lost).await
}

/// Phase 22: the class was saved - lay the plan on its calendar again (a timetable added, changed
/// or removed). Lessons the calendar has no room for stay without a date; a plan whose timetable
/// is gone keeps its lessons as its hours.
pub async fn relay(tx: &mut db::Tx, p: &Programme, class: &ClassData) -> ApiResult<()> {
    let lessons = db::lessons::list(tx, p.id).await?;
    let mut s = slots_of(class, p, &p.lost_slots)?;
    if !s.dated && p.hours.is_none() {
        let hours = i32::try_from(lessons.len())
            .unwrap_or(i32::MAX)
            .clamp(1, 400);
        db::programmes::set_hours(tx, p.id, Some(hours)).await?;
        s.avail = vec![PlanSlot::UNDATED; lessons.len()];
    }
    let placed = lay(lessons.len(), &s.avail);
    write(tx, p, &lessons, &placed, &p.lost_slots).await
}

/// Store the lessons' slots, the lost slots and the unit ranges.
async fn write(
    tx: &mut db::Tx,
    p: &Programme,
    lessons: &[Lesson],
    placed: &[PlanSlot],
    lost: &[LostSlot],
) -> ApiResult<()> {
    let rows: Vec<(Uuid, i32, Option<chrono::NaiveDate>)> = lessons
        .iter()
        .zip(placed)
        .map(|(l, s)| (l.id, s.period as i32, s.date))
        .collect();
    db::lesson_plan::set_slots(tx, &rows).await?;
    db::programmes::set_lost_slots(tx, p.id, lost).await?;
    if let Some(mut outline) = p.outline.clone() {
        let units: Vec<u32> = lessons.iter().map(|l| l.unit_index as u32).collect();
        let periods: Vec<u32> = placed.iter().map(|s| s.period).collect();
        unit_ranges(&mut outline.units, &units, &periods);
        db::programmes::set_outline(tx, p.id, &outline, &p.status).await?;
    }
    Ok(())
}

/// A lesson of an own programme with lessons ready: (lesson, its position, all lessons,
/// programme, class).
pub async fn own_lesson(
    state: &AppState,
    cu: &CurrentUser,
    id: Uuid,
) -> ApiResult<(Lesson, usize, Vec<Lesson>, Programme, ClassData)> {
    let school_id = cu.school_id().ok_or(ApiError::FORBIDDEN)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let lesson = db::lessons::get(&mut tx, id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    let (p, class) = owned(state, cu, lesson.programme_id).await?;
    if p.status != "lessons_ready" {
        return Err(ApiError::bad("programme_busy"));
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let all = db::lessons::list(&mut tx, p.id).await?;
    tx.commit().await?;
    let idx = all
        .iter()
        .position(|l| l.id == id)
        .ok_or(ApiError::NOT_FOUND)?;
    Ok((lesson, idx, all, p, class))
}

/// Refuse when a lesson after position `idx` already took place (it must not move).
pub fn no_done_after(all: &[Lesson], idx: usize) -> ApiResult<()> {
    if all.iter().skip(idx + 1).any(|l| l.status == "done") {
        Err(ApiError::bad("done_after"))
    } else {
        Ok(())
    }
}

//! Moves in the year plan (Phase 10): postponing a lesson (its slot is lost, later lessons move
//! on), repeat lessons inserted and removed, restoring a lost slot. Lessons that took place stay.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::plan_access::{
    PlanState, dated, no_done_after, own_lesson, reflow, slots_of, state_of,
};
use crate::routes::plan_blocks::flags;
use crate::routes::programme_access::owned;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use chrono::NaiveDate;
use db::lessons::LessonData;
use domain::plan::LostSlot;
use domain::plan::blocks::block_of;
use domain::plan::reflow::place;
use serde::Deserialize;
use uuid::Uuid;

/// Optional reason / topic.
#[derive(Deserialize, Default)]
pub struct TextReq {
    #[serde(default)]
    reason: String,
    #[serde(default)]
    topic: String,
}

/// The lesson did not take place: its slot is lost, it and every later lesson move one slot on.
pub async fn postpone(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    body: Option<Json<TextReq>>,
) -> ApiResult<Json<PlanState>> {
    let req = body.map(|b| b.0).unwrap_or_default();
    let (lesson, idx, all, p, class) = own_lesson(&state, &cu, id).await?;
    if lesson.status == "done" {
        return Err(ApiError::bad("lesson_done"));
    }
    no_done_after(&all, idx)?;
    let slots = slots_of(&class, &p, &p.lost_slots)?;
    dated(&slots)?;
    let avail = slots.avail;
    let placed = place(all.len(), &avail).ok_or(ApiError::bad("no_reserve"))?;
    if avail.len() <= all.len() {
        return Err(ApiError::bad("no_reserve"));
    }
    let slot = placed[idx];
    let date = slot.date.ok_or(ApiError::bad("plan_no_dates"))?;
    let mut lost = p.lost_slots.clone();
    lost.push(LostSlot {
        date,
        n: slot.n,
        reason: req.reason.trim().chars().take(200).collect(),
    });
    lost.sort_by_key(|l| (l.date, l.n));
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    reflow(&mut tx, &p, &class, &lost).await?;
    tx.commit().await?;
    Ok(Json(state_of(&state, &p, &class).await?))
}

/// Add a repeat lesson after this one - or, when later lessons already took place, after the last
/// of them (the first point still ahead). Uses one reserve slot.
pub async fn repeat(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    body: Option<Json<TextReq>>,
) -> ApiResult<Json<PlanState>> {
    let req = body.map(|b| b.0).unwrap_or_default();
    let (lesson, idx, all, p, class) = own_lesson(&state, &cu, id).await?;
    let anchor = all
        .iter()
        .rposition(|l| l.status == "done")
        .map_or(idx, |d| d.max(idx));
    // Phase 22 (C3): after the whole topic, never between its hours.
    let anchor = block_of(&flags(&all).0, anchor).end - 1;
    let after = &all[anchor];
    let avail = slots_of(&class, &p, &p.lost_slots)?.avail;
    if avail.len() <= all.len() {
        return Err(ApiError::bad("no_reserve"));
    }
    let topic: String = if req.topic.trim().is_empty() {
        format!("Powtórka: {}", lesson.topic)
    } else {
        req.topic.trim().to_string()
    };
    let topic: String = topic.chars().take(300).collect();
    let requirements: Vec<_> = lesson
        .requirements
        .iter()
        .cloned()
        .map(|mut r| {
            r.stage = "practice".into();
            r
        })
        .collect();
    let data = LessonData {
        topic: &topic,
        objectives: &lesson.objectives,
        activities: "Powtórzenie i utrwalenie: pytania, ćwiczenia z poprzedniej lekcji, omówienie trudności.",
        homework: None,
        reading: lesson.reading.as_deref(),
        requirements: &requirements,
        culture_refs: &lesson.culture_refs,
    };
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    db::lesson_plan::insert_after(
        &mut tx,
        p.school_id,
        p.id,
        after.seq,
        after.unit_index,
        after.period_index,
        after.date,
        &data,
    )
    .await?;
    reflow(&mut tx, &p, &class, &p.lost_slots).await?;
    tx.commit().await?;
    Ok(Json(state_of(&state, &p, &class).await?))
}

/// Remove a repeat lesson the teacher added.
pub async fn remove(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PlanState>> {
    let (lesson, idx, all, p, class) = own_lesson(&state, &cu, id).await?;
    if !lesson.added {
        return Err(ApiError::bad("not_removable"));
    }
    no_done_after(&all, idx)?;
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    // Phase 22 (C3): the hour after a removed topic start no longer continues anything.
    if let Some(next) = all.get(idx + 1).filter(|n| n.cont && !lesson.cont) {
        db::lessons::set_block(&mut tx, &[(next.id, false, next.topic.as_str())]).await?;
    }
    db::lesson_plan::remove_added(&mut tx, p.id, id, lesson.seq).await?;
    reflow(&mut tx, &p, &class, &p.lost_slots).await?;
    tx.commit().await?;
    Ok(Json(state_of(&state, &p, &class).await?))
}

/// Give a lost slot back to the plan (later lessons move one slot earlier).
pub async fn restore(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((id, date, n)): Path<(Uuid, NaiveDate, u8)>,
) -> ApiResult<Json<PlanState>> {
    let (p, class) = owned(&state, &cu, id).await?;
    dated(&slots_of(&class, &p, &p.lost_slots)?)?;
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    let all = db::lessons::list(&mut tx, id).await?;
    tx.commit().await?;
    if !p.lost_slots.iter().any(|l| l.date == date && l.n == n) {
        return Err(ApiError::NOT_FOUND);
    }
    // A done lesson the calendar has no room for (no date) is after every slot.
    if all
        .iter()
        .any(|l| l.status == "done" && l.date.is_none_or(|d| d >= date))
    {
        return Err(ApiError::bad("done_after"));
    }
    let lost: Vec<LostSlot> = p
        .lost_slots
        .iter()
        .filter(|l| !(l.date == date && l.n == n))
        .cloned()
        .collect();
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    reflow(&mut tx, &p, &class, &lost).await?;
    tx.commit().await?;
    Ok(Json(state_of(&state, &p, &class).await?))
}

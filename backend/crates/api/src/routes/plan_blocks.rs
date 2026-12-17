//! Phase 22 (C3, the pilot teacher's rozkład: "Temat · 2 godz."): topics of several hours. The teacher joins
//! a lesson to the topic before ("Połącz z poprzednią") or splits it off again; a topic is shared
//! by its hours, so renaming one hour renames them all. Dates and slots do not move.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::plan_access::{PlanState, own_lesson, state_of};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use db::lessons::Lesson;
use domain::plan::blocks::{JoinError, block_of, can_join};
use serde::Deserialize;
use uuid::Uuid;

/// Join (`cont: true`) or split (`cont: false`).
#[derive(Deserialize)]
pub struct ContReq {
    cont: bool,
}

/// The `cont` flags and units of a plan's lessons, in order.
pub fn flags(all: &[Lesson]) -> (Vec<bool>, Vec<i32>) {
    (
        all.iter().map(|l| l.cont).collect(),
        all.iter().map(|l| l.unit_index).collect(),
    )
}

/// Join the lesson (with its own further hours) to the topic before, or let it start a topic of
/// its own (its further hours stay with it). The topic stays until the teacher renames it.
pub async fn set_cont(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<ContReq>,
) -> ApiResult<Json<PlanState>> {
    let (lesson, idx, all, p, class) = own_lesson(&state, &cu, id).await?;
    let (cont, units) = flags(&all);
    let mut changes: Vec<(Uuid, bool, &str)> = Vec::new();
    if req.cont && !lesson.cont {
        can_join(&cont, &units, idx).map_err(|e| {
            ApiError::bad(match e {
                JoinError::UnitStart => "block_unit_start",
                JoinError::TooLong => "block_too_long",
            })
        })?;
        let topic = all[block_of(&cont, idx - 1).start].topic.as_str();
        for l in &all[block_of(&cont, idx)] {
            changes.push((l.id, true, topic));
        }
    } else if !req.cont && lesson.cont {
        changes.push((id, false, lesson.topic.as_str()));
    }
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    db::lessons::set_block(&mut tx, &changes).await?;
    tx.commit().await?;
    Ok(Json(state_of(&state, &p, &class).await?))
}

/// After a teacher's edit of a lesson's topic: the other hours of its topic take it too.
pub async fn share_topic(
    tx: &mut db::Tx,
    programme_id: Uuid,
    id: Uuid,
    topic: &str,
) -> ApiResult<()> {
    let all = db::lessons::list(tx, programme_id).await?;
    let Some(i) = all.iter().position(|l| l.id == id) else {
        return Ok(());
    };
    let (cont, _) = flags(&all);
    let changes: Vec<(Uuid, bool, &str)> = all[block_of(&cont, i)]
        .iter()
        .filter(|l| l.id != id && l.topic != topic)
        .map(|l| (l.id, l.cont, topic))
        .collect();
    db::lessons::set_block(tx, &changes).await?;
    Ok(())
}

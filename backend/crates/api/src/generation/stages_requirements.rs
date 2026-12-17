//! Phase 25 B6 (2026-12-12; the user: "Drop, offer the map"): the stage `requirements` - the
//! podstawa's requirements for one dział's lessons as they are, after the plan moved to the next
//! school year onto the new primary text (`db::class_year::copy_work` drops the old codes).
//!
//! Only the requirements change, and only in lessons that have none: a tag the teacher added
//! since the move stays as it is. The gateway answers with the same lessons (`/v1/tasks/
//! requirements`, in the chat `/v1/prompts|paste/requirements`); a lesson changed or removed
//! meanwhile is matched by its id, not its place.

use super::{Ctx, Failure};
use crate::generation::chat::ask;
use crate::state::AppState;
use db::jobs::Job;
use domain::generation::{LessonDraft, LessonsResult, RequirementsTask, Usage};
use domain::plan::official::align_tags;

/// The dział's lessons that have no requirements yet, with their ids.
fn untagged(all: Vec<db::lessons::Lesson>, unit: i32) -> (Vec<uuid::Uuid>, Vec<LessonDraft>) {
    all.into_iter()
        .filter(|l| l.unit_index == unit && l.requirements.is_empty())
        .map(|l| {
            (
                l.id,
                LessonDraft {
                    topic: l.topic,
                    objectives: l.objectives,
                    activities: l.activities,
                    homework: l.homework,
                    reading: l.reading,
                    requirements: Vec::new(),
                    culture_refs: l.culture_refs,
                    continues: l.cont,
                },
            )
        })
        .unzip()
}

pub(super) async fn requirements(state: &AppState, job: &Job, c: Ctx) -> Result<Usage, Failure> {
    let outline = c.programme.outline.clone().ok_or(Failure::Missing)?;
    let unit_index = job.unit_index.ok_or(Failure::Missing)?;
    let mut tx = db::system_tx(&state.db).await?;
    let all = db::lessons::list(&mut tx, c.programme.id).await?;
    tx.commit().await?;
    let (ids, lessons) = untagged(all, unit_index);
    // Nothing to match: every lesson of the dział has its requirements, or there is no podstawa.
    if lessons.is_empty() || c.context.podstawa.is_empty() {
        return Ok(Usage::default());
    }
    let official = c.context.podstawa.clone();
    let task = RequirementsTask {
        context: c.context,
        outline,
        unit_index: unit_index as u32,
        lessons,
    };
    let r: LessonsResult = ask(
        state,
        &c.code,
        &c.chat,
        &c.job_id,
        "/v1/tasks/requirements",
        &task,
    )
    .await?;
    let mut tx = db::system_tx(&state.db).await?;
    for (id, mut draft) in ids.into_iter().zip(r.lessons) {
        align_tags(&mut draft.requirements, &official);
        if !draft.requirements.is_empty() {
            db::lessons::fill_requirements(&mut tx, id, &draft.requirements).await?;
        }
    }
    tx.commit().await?;
    Ok(r.usage)
}

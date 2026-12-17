//! Phase 23 Stage 3, step A4: every homework given to a class and how one pupil did - for that
//! pupil's report. Work left open past its deadline is handed in first, as everywhere.

use super::pupil_work::{close_overdue, state_of, tasks_of};
use super::review::auto_of;
use super::teacher::built;
use crate::error::ApiResult;
use crate::state::AppState;
use chrono::{DateTime, Utc};
use db::homework::submissions::Submission;
use domain::homework::task::max_points;
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

/// One homework and the pupil's result.
#[derive(Debug, Clone, Serialize)]
pub struct SeatWork {
    /// Homework.
    pub id: Uuid,
    /// Title.
    pub title: String,
    /// worksheet | quiz | test | exam.
    pub source: String,
    /// Given to the class.
    pub given_at: DateTime<Utc>,
    /// Handed in.
    pub submitted_at: Option<DateTime<Utc>>,
    /// todo | missed | started | submitted | returned
    pub state: &'static str,
    /// The teacher's points, else the automatic check's; `None` before it is handed in.
    pub points: Option<u32>,
    /// The points are the result: the teacher saved a grade, or every task was checked
    /// automatically. Otherwise the open tasks still count nothing.
    pub graded: bool,
    /// Points of the pupil's group's tasks.
    pub max: u32,
    /// The mark.
    pub mark: Option<String>,
    /// The descriptive grade.
    pub feedback: Option<String>,
}

/// The work's points are its result (2026-12-12, live check: a test waiting for its grade stood in
/// the report as 30%).
fn graded(s: &Submission) -> bool {
    let all_checked = || {
        s.checked
            .as_ref()
            .and_then(Value::as_array)
            .is_some_and(|l| !l.is_empty() && l.iter().all(|c| c["right"].is_boolean()))
    };
    s.submitted_at.is_some() && (s.task_notes.is_some() || all_checked())
}

/// The class's given homework with this pupil's results, oldest first.
pub async fn of_seat(
    state: &AppState,
    school_id: Uuid,
    class_id: Uuid,
    seat_id: Uuid,
) -> ApiResult<Vec<SeatWork>> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let all = db::homework::assignments::of_class(&mut tx, class_id).await?;
    let mut mine = db::homework::submissions::of_seat(&mut tx, seat_id).await?;
    tx.commit().await?;
    let now = Utc::now();
    let mut out = Vec::new();
    for h in all {
        let Some(given_at) = h.given_at else { continue };
        let b = built(&h)?;
        let s = match mine.iter().position(|s| s.homework_id == h.id) {
            Some(i) => Some(close_overdue(state, &h, &b, mine.swap_remove(i)).await?),
            None => None,
        };
        let variant = s.as_ref().map_or("", |s| s.variant.as_str());
        let points = s.as_ref().filter(|s| s.submitted_at.is_some()).map(|s| {
            s.task_notes
                .as_ref()
                .and_then(|t| t["total"].as_u64())
                .unwrap_or_else(|| auto_of(s).values().sum()) as u32
        });
        out.push(SeatWork {
            id: h.id,
            state: state_of(&h, s.as_ref(), now),
            max: max_points(tasks_of(&b, variant)),
            points,
            graded: s.as_ref().is_some_and(graded),
            submitted_at: s.as_ref().and_then(|s| s.submitted_at),
            mark: s.as_ref().and_then(|s| s.mark.clone()),
            feedback: s.and_then(|s| s.feedback),
            title: h.title,
            source: h.source,
            given_at,
        });
    }
    out.sort_by_key(|w| w.given_at);
    Ok(out)
}

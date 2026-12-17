//! Phase 23 Stage 2, step H5: the teacher's review of a homework - every pupil's work by register
//! number with the answers beside the key and the automatic check; the grade (a descriptive one,
//! a mark, points and a note per task) saved, returned to the pupil or taken back; and a CSV of
//! the points and marks for the e-register. The assistant's draft is in `review_ai.rs`.

use super::pupil_work::{close_overdue, tasks_of};
use super::teacher::{built, guard, load};
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::IntoResponse;
use chrono::{DateTime, Utc};
use db::homework::assignments::Homework;
use db::homework::submissions::{Grade, Submission};
use domain::homework::task::{Built, Task, max_points};
use domain::studio::GradeStep;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use uuid::Uuid;

const FEEDBACK_CHARS: usize = 5_000;
const MARK_CHARS: usize = 40;
const NOTE_CHARS: usize = 500;

/// One pupil's work as the teacher reviews it (the answers only once handed in).
#[derive(Serialize)]
pub struct WorkRow {
    /// Id.
    pub id: Uuid,
    /// Register number.
    pub number: i16,
    /// Group.
    pub variant: String,
    /// Started.
    pub started_at: DateTime<Utc>,
    /// The pupil's deadline.
    pub due_at: DateTime<Utc>,
    /// Handed in.
    pub submitted_at: Option<DateTime<Utc>>,
    /// Answers (handed-in work only).
    pub answers: Value,
    /// The automatic check per task.
    pub checked: Value,
    /// Points of the automatic check.
    pub auto_points: u32,
    /// Points of the group's tasks.
    pub max_points: u32,
    /// The assistant's last draft.
    pub draft: Option<Value>,
    /// The descriptive grade.
    pub feedback: Option<String>,
    /// The mark.
    pub mark: Option<String>,
    /// `{notes, points, total}`.
    pub task_notes: Option<Value>,
    /// Returned to the pupil.
    pub returned_at: Option<DateTime<Utc>>,
    /// Step A5: the pupil's own tasks, when they had a version.
    pub own_tasks: Option<Value>,
}

/// The review of one homework.
#[derive(Serialize)]
pub struct Review {
    /// Works by register number.
    pub items: Vec<WorkRow>,
    /// Register numbers that have not started.
    pub missing: Vec<i16>,
    /// The teacher's assistant is their own chat (copy and paste the draft).
    pub chat: bool,
    /// The scale for a mark from points.
    pub scale: Vec<GradeStep>,
}

/// Points of the automatic check per task.
pub(super) fn auto_of(s: &Submission) -> BTreeMap<u64, u64> {
    s.checked
        .as_ref()
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|c| Some((c["n"].as_u64()?, c["points"].as_u64().unwrap_or(0))))
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn row(b: &Built, number: i16, s: Submission) -> WorkRow {
    let handed_in = s.submitted_at.is_some();
    WorkRow {
        id: s.id,
        number,
        auto_points: auto_of(&s).values().map(|p| *p as u32).sum(),
        max_points: max_points(tasks_of(b, &s.variant)),
        answers: if handed_in { s.answers } else { json!({}) },
        checked: s.checked.unwrap_or_else(|| json!([])),
        variant: s.variant,
        started_at: s.started_at,
        due_at: s.due_at,
        submitted_at: s.submitted_at,
        draft: s.draft,
        feedback: s.feedback,
        mark: s.mark,
        task_notes: s.task_notes,
        returned_at: s.returned_at,
        own_tasks: s.own,
    }
}

/// Every work of a homework by number, work left open past its deadline handed in first.
async fn works(
    state: &AppState,
    school_id: Uuid,
    h: &Homework,
    b: &Built,
) -> ApiResult<Vec<(i16, Submission)>> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let list = db::homework::submissions::of_homework(&mut tx, h.id).await?;
    tx.commit().await?;
    let mut out = Vec::with_capacity(list.len());
    for (n, s) in list {
        out.push((n, close_overdue(state, h, b, s).await?));
    }
    Ok(out)
}

/// One work of this homework, handed in if overdue.
pub(super) async fn one_work(
    state: &AppState,
    school_id: Uuid,
    h: &Homework,
    b: &Built,
    sid: Uuid,
) -> ApiResult<(i16, Submission)> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let s = db::homework::submissions::by_id(&mut tx, h.id, sid)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let number = db::homework::seats::list(&mut tx, h.class_id)
        .await?
        .into_iter()
        .find(|seat| seat.id == s.seat_id)
        .map_or(0, |seat| seat.number);
    tx.commit().await?;
    Ok((number, close_overdue(state, h, b, s).await?))
}

/// `GET /api/classes/{id}/homework/{hid}/work`.
pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<Review>> {
    let school_id = guard(&state, &cu, class_id).await?;
    let h = load(&state, school_id, class_id, id).await?;
    let b = built(&h)?;
    let works = works(&state, school_id, &h, &b).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let seats = db::homework::seats::list(&mut tx, class_id).await?;
    let chat = crate::ai::is_chat(&mut tx, &state.config.kit_ai, school_id, cu.user.id).await?;
    tx.commit().await?;
    let missing = seats
        .iter()
        .map(|s| s.number)
        .filter(|n| !works.iter().any(|(w, _)| w == n))
        .collect();
    let items = works.into_iter().map(|(n, s)| row(&b, n, s)).collect();
    Ok(Json(Review {
        items,
        missing,
        chat,
        scale: b.scale,
    }))
}

/// The teacher's grade: as the draft gives it, so a draft fills the form as it is.
#[derive(Deserialize)]
pub struct GradeReq {
    #[serde(default)]
    feedback: String,
    #[serde(default)]
    mark: String,
    /// Note per task number.
    #[serde(default)]
    notes: BTreeMap<String, String>,
    /// Points per task number (a task left out keeps the automatic check's points).
    #[serde(default)]
    points: BTreeMap<String, u16>,
    /// Returned to the pupil (false: kept for later, or taken back).
    #[serde(default)]
    returned: bool,
}

fn task_of<'a>(tasks: &'a [Task], n: &str) -> Option<&'a Task> {
    tasks
        .iter()
        .find(|t| t.kind != "example" && t.n.to_string() == n)
}

/// The grade checked against the tasks: `{notes, points, total}`.
fn task_notes(tasks: &[Task], s: &Submission, req: &GradeReq) -> ApiResult<Value> {
    let bad = || ApiError::bad("invalid_grade");
    let mut notes = Map::new();
    for (n, text) in &req.notes {
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        task_of(tasks, n).ok_or_else(bad)?;
        if text.chars().count() > NOTE_CHARS {
            return Err(bad());
        }
        notes.insert(n.clone(), json!(text));
    }
    let mut points = Map::new();
    for (n, p) in &req.points {
        let t = task_of(tasks, n).ok_or_else(bad)?;
        if *p > t.points {
            return Err(bad());
        }
        points.insert(n.clone(), json!(p));
    }
    let auto = auto_of(s);
    let total: u64 = tasks
        .iter()
        .filter(|t| t.kind != "example")
        .map(|t| {
            let n = t.n.to_string();
            points
                .get(&n)
                .and_then(Value::as_u64)
                .unwrap_or_else(|| auto.get(&u64::from(t.n)).copied().unwrap_or(0))
        })
        .sum();
    Ok(json!({ "notes": notes, "points": points, "total": total }))
}

/// `PUT /api/classes/{id}/homework/{hid}/work/{sid}` - save the grade, return it or take it back.
pub async fn save(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id, sid)): Path<(Uuid, Uuid, Uuid)>,
    Json(req): Json<GradeReq>,
) -> ApiResult<Json<WorkRow>> {
    let school_id = guard(&state, &cu, class_id).await?;
    let h = load(&state, school_id, class_id, id).await?;
    let b = built(&h)?;
    let (number, s) = one_work(&state, school_id, &h, &b, sid).await?;
    if s.submitted_at.is_none() {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "homework_not_submitted",
        ));
    }
    let feedback = req.feedback.trim();
    let mark = req.mark.trim();
    if feedback.chars().count() > FEEDBACK_CHARS || mark.chars().count() > MARK_CHARS {
        return Err(ApiError::bad("invalid_grade"));
    }
    let notes = task_notes(tasks_of(&b, &s.variant), &s, &req)?;
    let returned_at = req.returned.then(|| s.returned_at.unwrap_or_else(Utc::now));
    let grade = Grade {
        feedback: (!feedback.is_empty()).then_some(feedback),
        mark: (!mark.is_empty()).then_some(mark),
        task_notes: &notes,
        returned_at,
    };
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::homework::submissions::grade(&mut tx, s.id, &grade).await?;
    if req.returned != s.returned_at.is_some() {
        let event = if req.returned {
            "homework_returned"
        } else {
            "homework_return_taken_back"
        };
        let detail = json!({ "class_id": class_id, "homework_id": h.id, "number": number });
        db::audit::record(&mut tx, Some(school_id), Some(cu.user.id), event, detail).await?;
    }
    let s = db::homework::submissions::by_id(&mut tx, h.id, s.id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    Ok(Json(row(&b, number, s)))
}

/// `GET /api/classes/{id}/homework/{hid}/csv` - number, points, maximum, mark, state; for the
/// e-register (semicolons and a BOM, so a Polish spreadsheet opens it as it is).
pub async fn csv(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id)): Path<(Uuid, Uuid)>,
) -> ApiResult<impl IntoResponse> {
    let school_id = guard(&state, &cu, class_id).await?;
    let h = load(&state, school_id, class_id, id).await?;
    let b = built(&h)?;
    let works = works(&state, school_id, &h, &b).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let seats = db::homework::seats::list(&mut tx, class_id).await?;
    tx.commit().await?;
    let mut out = String::from("\u{feff}Nr;Punkty;Maks.;Ocena;Stan\r\n");
    for seat in &seats {
        let Some((_, s)) = works.iter().find(|(n, _)| *n == seat.number) else {
            out.push_str(&format!("{};;;;nie rozpoczęta\r\n", seat.number));
            continue;
        };
        let max = max_points(tasks_of(&b, &s.variant));
        let points = s
            .task_notes
            .as_ref()
            .and_then(|t| t["total"].as_u64())
            .unwrap_or_else(|| auto_of(s).values().sum());
        let state_of = match (s.submitted_at, s.returned_at) {
            (_, Some(_)) => "zwrócona",
            (Some(_), None) => "oddana",
            (None, _) => "w trakcie",
        };
        let points = if s.submitted_at.is_some() {
            points.to_string()
        } else {
            String::new()
        };
        let mark = s
            .mark
            .as_deref()
            .unwrap_or_default()
            .replace([';', '\r', '\n'], " ");
        out.push_str(&format!(
            "{};{points};{max};{mark};{state_of}\r\n",
            seat.number
        ));
    }
    let name = format!("{}.csv", h.title.trim());
    Ok((
        [
            (CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (
                CONTENT_DISPOSITION,
                crate::routes::class_files::disposition(&name),
            ),
        ],
        out,
    ))
}

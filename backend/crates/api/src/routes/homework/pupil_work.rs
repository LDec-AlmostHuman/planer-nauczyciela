//! Phase 23 Stage 2, step H4: the signed-in pupil's homework on the class's page - the list, one
//! homework (its tasks only after "Rozpocznij", so a timed one cannot be read before the clock
//! starts), the start on the server's clock with the group by register number, answers saved as
//! the pupil writes, "Oddaj". Work left open past its deadline is handed in with what was saved.
//! The automatic check is shown to the pupil only with the teacher's returned grade.

use super::pupil::pupil_of;
use super::teacher::built;
use crate::auth::client_ip::ClientIp;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use chrono::{DateTime, Utc};
use db::homework::assignments::Homework;
use db::homework::seats::Seat;
use db::homework::submissions::Submission;
use domain::homework::task::{Built, Task, check, max_points, variant_for};
use domain::homework::{answers, window};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use uuid::Uuid;

/// The tasks of a group.
pub(super) fn tasks_of<'a>(b: &'a Built, variant: &str) -> &'a [Task] {
    b.variants
        .iter()
        .find(|v| v.name == variant)
        .or(b.variants.first())
        .map_or(&[][..], |v| v.tasks.as_slice())
}

/// The tasks as the pupil saw them: their own version (step A5), else the group's.
pub(super) fn seen(b: &Built, s: &Submission) -> Vec<Task> {
    s.own
        .clone()
        .and_then(|own| serde_json::from_value(own).ok())
        .unwrap_or_else(|| tasks_of(b, &s.variant).to_vec())
}

/// The automatic check of a work's answers.
pub(super) fn checked(b: &Built, s: &Submission) -> Value {
    let tasks = tasks_of(b, &s.variant);
    let key = b
        .key
        .iter()
        .find(|k| k.name == s.variant)
        .map_or(&[][..], |k| k.items.as_slice());
    let empty = Map::new();
    json!(check(tasks, key, s.answers.as_object().unwrap_or(&empty)))
}

/// Hand in work left open past its deadline, with what was saved (at the deadline).
pub(super) async fn close_overdue(
    state: &AppState,
    h: &Homework,
    b: &Built,
    s: Submission,
) -> ApiResult<Submission> {
    if s.submitted_at.is_some() || window::in_time(s.due_at, Utc::now()) {
        return Ok(s);
    }
    let mut tx = db::tenant_tx(&state.db, s.school_id).await?;
    db::homework::submissions::submit(&mut tx, s.id, s.due_at, &checked(b, &s)).await?;
    let s = db::homework::submissions::get(&mut tx, h.id, s.seat_id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    Ok(s)
}

/// Where a pupil's homework stands.
pub(super) fn state_of(h: &Homework, s: Option<&Submission>, now: DateTime<Utc>) -> &'static str {
    match s {
        Some(s) if s.returned_at.is_some() => "returned",
        Some(s) if s.submitted_at.is_some() => "submitted",
        Some(_) => "started",
        None => match window::phase(h.given_at.is_some(), h.opens_at, h.closes_at, now) {
            window::Phase::Open => "todo",
            _ => "missed",
        },
    }
}

/// The window's end with the pupil's added minutes (`visible` leaves them only for who has them).
fn work_until(h: &Homework) -> Option<DateTime<Utc>> {
    let extra = chrono::Duration::minutes(h.extra_minutes.unwrap_or(0).into());
    h.closes_at.map(|c| c + extra)
}

/// A homework in the pupil's list.
#[derive(Serialize)]
pub struct WorkItem {
    /// Id.
    pub id: Uuid,
    /// Title.
    pub title: String,
    /// worksheet | quiz | test | exam.
    pub source: String,
    /// Hand in by.
    pub closes_at: Option<DateTime<Utc>>,
    /// Step A5: the latest a pupil with added time may work, when they start before `closes_at`.
    pub work_until: Option<DateTime<Utc>>,
    /// Time limit.
    pub minutes: Option<i16>,
    /// todo | started | submitted | returned | missed.
    pub state: &'static str,
    /// The pupil's own deadline, once started.
    pub due_at: Option<DateTime<Utc>>,
    /// The returned mark.
    pub mark: Option<String>,
}

/// The class's given homework the pupil can see now, with the pupil's work on it.
async fn visible(
    state: &AppState,
    class_id: Uuid,
    seat: &Seat,
) -> ApiResult<Vec<(Homework, Built, Option<Submission>)>> {
    let now = Utc::now();
    let mut tx = db::tenant_tx(&state.db, seat.school_id).await?;
    let all = db::homework::assignments::of_class(&mut tx, class_id).await?;
    let subs = db::homework::submissions::of_seat(&mut tx, seat.id).await?;
    let more_time = state.config.adaptation
        && db::adapt::profiles::of_seat(&mut tx, seat.id)
            .await?
            .is_some_and(|p| p.needs.iter().any(|n| n == "more_time"));
    tx.commit().await?;
    let mut out = Vec::new();
    for mut h in all {
        // Step A5: from here on `minutes` is this pupil's limit and `extra_minutes` what was added.
        h.extra_minutes = h
            .extra_minutes
            .filter(|_| h.adapt && more_time && h.minutes.is_some());
        h.minutes = h.minutes.map(|m| m + h.extra_minutes.unwrap_or(0));
        if h.given_at.is_none() || h.opens_at.is_none_or(|o| o > now) {
            continue;
        }
        let b = built(&h)?;
        let s = match subs.iter().find(|s| s.homework_id == h.id) {
            Some(s) => Some(close_overdue(state, &h, &b, s.clone()).await?),
            None => None,
        };
        out.push((h, b, s));
    }
    Ok(out)
}

/// `GET /api/public/class/{code}/homework`.
pub async fn list(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Path(code): Path<String>,
    headers: HeaderMap,
) -> ApiResult<Json<Vec<WorkItem>>> {
    let (c, seat) = pupil_of(&state, &ip, &code, &headers).await?;
    let now = Utc::now();
    let items = visible(&state, c.class_id, &seat)
        .await?
        .into_iter()
        .map(|(h, _, s)| WorkItem {
            id: h.id,
            state: state_of(&h, s.as_ref(), now),
            work_until: work_until(&h),
            title: h.title,
            source: h.source,
            closes_at: h.closes_at,
            minutes: h.minutes,
            due_at: s.as_ref().map(|s| s.due_at),
            mark: s.and_then(|s| s.returned_at.and(s.mark)),
        })
        .collect();
    Ok(Json(items))
}

/// One homework as the pupil sees it.
#[derive(Serialize)]
pub struct WorkView {
    /// The list's fields.
    #[serde(flatten)]
    pub item: WorkItem,
    /// Instructions.
    pub intro: String,
    /// Copy and paste blocked.
    pub block_paste: bool,
    /// The pupil's group.
    pub variant: Option<String>,
    /// The tasks - only once started.
    pub tasks: Option<Vec<Task>>,
    /// The answers saved.
    pub answers: Value,
    /// Seconds left of the pupil's own time (while working).
    pub seconds_left: Option<i64>,
    /// Handed in.
    pub submitted_at: Option<DateTime<Utc>>,
    /// Returned: the descriptive grade, the mark, notes per task, the automatic check, points.
    pub returned: Option<Value>,
}

fn view(h: Homework, b: &Built, s: Option<Submission>) -> WorkView {
    let now = Utc::now();
    let state = state_of(&h, s.as_ref(), now);
    let tasks = s.as_ref().map(|s| seen(b, s));
    let returned = s.as_ref().filter(|s| s.returned_at.is_some()).map(|s| {
        let notes = s.task_notes.clone().unwrap_or_else(|| json!({}));
        let auto: Vec<Value> = s.checked.as_ref().and_then(Value::as_array).cloned().unwrap_or_default();
        let max = max_points(tasks_of(b, &s.variant));
        json!({ "feedback": s.feedback, "mark": s.mark, "notes": notes.get("notes").cloned().unwrap_or(json!({})),
                "points": notes.get("points").cloned().unwrap_or(json!({})), "checked": auto, "max_points": max,
                "total": notes.get("total").cloned().unwrap_or(Value::Null) })
    });
    WorkView {
        intro: b.intro.clone(),
        block_paste: h.block_paste,
        variant: s.as_ref().map(|s| s.variant.clone()),
        tasks,
        answers: s.as_ref().map_or(json!({}), |s| s.answers.clone()),
        seconds_left: s
            .as_ref()
            .filter(|s| s.submitted_at.is_none())
            .map(|s| window::seconds_left(s.due_at, now)),
        submitted_at: s.as_ref().and_then(|s| s.submitted_at),
        returned,
        item: WorkItem {
            id: h.id,
            state,
            work_until: work_until(&h),
            title: h.title,
            source: h.source,
            closes_at: h.closes_at,
            minutes: h.minutes,
            due_at: s.as_ref().map(|s| s.due_at),
            mark: s.and_then(|s| s.returned_at.and(s.mark)),
        },
    }
}

/// The pupil, a homework they can see, its content and their work on it.
async fn one(
    state: &AppState,
    ip: &str,
    code: &str,
    headers: &HeaderMap,
    id: Uuid,
) -> ApiResult<(Seat, Homework, Built, Option<Submission>)> {
    let (c, seat) = pupil_of(state, ip, code, headers).await?;
    let (h, b, s) = visible(state, c.class_id, &seat)
        .await?
        .into_iter()
        .find(|(h, _, _)| h.id == id)
        .ok_or(ApiError::NOT_FOUND)?;
    Ok((seat, h, b, s))
}

/// `GET /api/public/class/{code}/homework/{hid}`.
pub async fn get(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Path((code, id)): Path<(String, Uuid)>,
    headers: HeaderMap,
) -> ApiResult<Json<WorkView>> {
    let (_, h, b, s) = one(&state, &ip, &code, &headers, id).await?;
    Ok(Json(view(h, &b, s)))
}

/// `POST /api/public/class/{code}/homework/{hid}/start` - "Rozpocznij" (a second start changes
/// nothing): the group by register number, the deadline from now.
pub async fn start(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Path((code, id)): Path<(String, Uuid)>,
    headers: HeaderMap,
) -> ApiResult<Json<WorkView>> {
    let (seat, h, b, s) = one(&state, &ip, &code, &headers, id).await?;
    if s.is_some() {
        return Ok(Json(view(h, &b, s)));
    }
    let now = Utc::now();
    let closes = match (
        window::phase(h.given_at.is_some(), h.opens_at, h.closes_at, now),
        h.closes_at,
    ) {
        (window::Phase::Open, Some(c)) => c,
        _ => return Err(ApiError::bad("homework_closed")),
    };
    let group = &b.variants[variant_for(seat.number, b.variants.len())];
    // Added time is added to the window's end too: a test of 45 minutes in a window of 45.
    let due = window::due_at(now, work_until(&h).unwrap_or(closes), h.minutes);
    let mut tx = db::tenant_tx(&state.db, seat.school_id).await?;
    let own = if h.adapt && state.config.adaptation {
        crate::routes::adapt::homework_versions::approved(&mut tx, h.id, seat.id, &group.tasks)
            .await?
    } else {
        None
    };
    let s = db::homework::submissions::start(
        &mut tx,
        seat.school_id,
        h.id,
        seat.id,
        &group.name,
        due,
        own.as_ref(),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(view(h, &b, Some(s))))
}

/// The answers as written so far.
#[derive(Deserialize)]
pub struct AnswersReq {
    /// `{"1": "text", "2": 1}`.
    pub answers: Value,
}

fn time_over() -> ApiError {
    ApiError::new(StatusCode::CONFLICT, "time_over")
}

/// The pupil's open work (started, not handed in, still in time).
async fn open_work(
    state: &AppState,
    ip: &str,
    code: &str,
    headers: &HeaderMap,
    id: Uuid,
) -> ApiResult<(Homework, Built, Submission)> {
    let (_, h, b, s) = one(state, ip, code, headers, id).await?;
    let s = s.ok_or(ApiError::bad("homework_not_started"))?;
    if s.submitted_at.is_some() {
        return Err(time_over());
    }
    Ok((h, b, s))
}

/// `PUT /api/public/class/{code}/homework/{hid}/answers` - saved as the pupil writes.
pub async fn save(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Path((code, id)): Path<(String, Uuid)>,
    headers: HeaderMap,
    Json(req): Json<AnswersReq>,
) -> ApiResult<Json<Value>> {
    let (_, b, s) = open_work(&state, &ip, &code, &headers, id).await?;
    let now = Utc::now();
    let kept = Value::Object(answers::clean(tasks_of(&b, &s.variant), &req.answers));
    let mut tx = db::tenant_tx(&state.db, s.school_id).await?;
    db::homework::submissions::save(&mut tx, s.id, &kept, now).await?;
    tx.commit().await?;
    Ok(Json(
        json!({ "saved_at": now, "seconds_left": window::seconds_left(s.due_at, now) }),
    ))
}

/// `POST /api/public/class/{code}/homework/{hid}/submit` - "Oddaj" with the last answers.
pub async fn submit(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Path((code, id)): Path<(String, Uuid)>,
    headers: HeaderMap,
    Json(req): Json<AnswersReq>,
) -> ApiResult<Json<WorkView>> {
    let (_, h, b, s) = one(&state, &ip, &code, &headers, id).await?;
    let s = s.ok_or(ApiError::bad("homework_not_started"))?;
    if s.submitted_at.is_none() {
        let now = Utc::now();
        let kept = Value::Object(answers::clean(tasks_of(&b, &s.variant), &req.answers));
        let mut s = s;
        s.answers = kept;
        let mut tx = db::tenant_tx(&state.db, s.school_id).await?;
        db::homework::submissions::save(&mut tx, s.id, &s.answers, now).await?;
        db::homework::submissions::submit(&mut tx, s.id, now, &checked(&b, &s)).await?;
        tx.commit().await?;
    }
    let (_, h2, b, s) = one(&state, &ip, &code, &headers, h.id).await?;
    Ok(Json(view(h2, &b, s)))
}

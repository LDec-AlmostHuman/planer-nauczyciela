//! Phase 23 Stage 1 (the pilot teacher's prototype: "Witaj w Twojej klasie"): the pupils' public pages of a
//! class, reached with its code. No accounts, no login, and nothing about a pupil is kept - not
//! the IP (the rate limits count in memory only), not what they open or answer; a lesson's
//! `opens` goes up by one, a number without anything else. Only while the module is on, the code
//! is switched on and not expired, and the school's licence is valid.

use crate::auth::client_ip::ClientIp;
use crate::error::{ApiError, ApiResult};
use crate::routes::homework::pupil::seat_in;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use chrono::{NaiveDate, Utc};
use db::pupils::ClassCode;
use domain::adapt::version::with_version;
use domain::studio::pupil::normalize_code;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

pub(crate) fn limited() -> ApiError {
    ApiError::new(StatusCode::TOO_MANY_REQUESTS, "rate_limited")
}

/// The class of a typed code, when pupils may come in now. A code that lets nobody in counts
/// against the IP's allowance of wrong codes; once it is used up, every code is refused until
/// the window passes - a right one too, so guessing learns nothing.
pub(crate) async fn class_of(state: &AppState, ip: &str, typed: &str) -> ApiResult<ClassCode> {
    if !state.config.pupil_module {
        return Err(ApiError::NOT_FOUND);
    }
    if !state.limits.pupil_pages.allow(ip) || state.limits.pupil_codes.blocked(ip) {
        return Err(limited());
    }
    let found = match normalize_code(typed) {
        Some(code) => {
            let mut tx = db::system_tx(&state.db).await?;
            let c = db::pupils::by_code(&mut tx, &code).await?;
            let licences = match &c {
                Some(c) => db::licences::load_verified(&mut tx, c.school_id, &state.keys).await?,
                None => Vec::new(),
            };
            tx.commit().await?;
            let licensed = licences.iter().any(|l| l.covers((state.today)()));
            c.filter(|c| licensed && c.open(Utc::now()))
        }
        None => None,
    };
    match found {
        Some(c) => Ok(c),
        None => {
            state.limits.pupil_codes.allow(ip);
            Err(ApiError::NOT_FOUND)
        }
    }
}

/// A lesson in the class's list.
#[derive(Serialize)]
pub struct LessonItem {
    /// Lesson (its design).
    pub id: Uuid,
    /// Topic.
    pub topic: String,
    /// The plan lesson's date, if any.
    pub date: Option<NaiveDate>,
    /// Kinds of materials in it.
    pub kinds: Vec<String>,
}

/// The pupils' page of the class.
#[derive(Serialize)]
pub struct ClassPage {
    /// Class name, e.g. "2A" (no teacher or school).
    pub name: String,
    /// Subject code.
    pub subject: String,
    /// The teacher's own name of the subject.
    pub subject_name: Option<String>,
    /// "Sala lekcyjna".
    pub meeting_url: Option<String>,
    /// Shared lessons, in the plan's order.
    pub lessons: Vec<LessonItem>,
    /// Phase 23 Stage 2: homework is on - pupils sign in with register number and PIN (the kit's
    /// pupils' port serves no `/api/meta/features`, so the page learns it here).
    pub homework: bool,
    /// Phase 23 Stage 3: a signed-in pupil's settings are kept with their number.
    pub adapts: bool,
}

fn kinds(materials: &Value) -> Vec<String> {
    materials
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| m["kind"].as_str().map(String::from))
        .collect()
}

/// `GET /api/public/class/{code}`.
pub async fn class(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Path(code): Path<String>,
) -> ApiResult<Json<ClassPage>> {
    let c = class_of(&state, &ip, &code).await?;
    let mut tx = db::system_tx(&state.db).await?;
    let class = db::classes::get(&mut tx, c.class_id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let shared = db::pupils::of_class(&mut tx, c.class_id).await?;
    tx.commit().await?;
    Ok(Json(ClassPage {
        name: class.input.name,
        subject: class.input.subject,
        subject_name: class.input.subject_name,
        meeting_url: c.meeting_url,
        lessons: shared
            .into_iter()
            .map(|s| LessonItem {
                kinds: kinds(&s.materials),
                id: s.design_id,
                topic: s.topic,
                date: s.date,
            })
            .collect(),
        homework: state.config.homework,
        adapts: state.config.adaptation,
    }))
}

/// One shared lesson for the pupils.
#[derive(Serialize)]
pub struct LessonPage {
    /// Topic.
    pub topic: String,
    /// The plan lesson's date, if any.
    pub date: Option<NaiveDate>,
    /// The pupils' materials as shared: `[{kind, content}]`.
    pub materials: Value,
    /// Phase 23 Stage 3: a pupil may sign in here too (number and PIN).
    pub adapts: bool,
    /// The signed-in pupil's register number these materials are for; `None` - nobody is signed
    /// in and they are the class's.
    pub pupil: Option<i16>,
    /// The materials are that pupil's own version, approved by the teacher.
    pub own: bool,
}

/// `?preview=true`: the teacher's "Zobacz u ucznia" - not counted as a pupil's visit.
#[derive(Deserialize)]
pub struct LessonQuery {
    #[serde(default)]
    preview: bool,
    /// The same visit asks again after the pupil signed in or out - counted once.
    #[serde(default)]
    again: bool,
}

/// Phase 23 Stage 3 (A3): the lesson of the signed-in pupil - their number, and their own version's
/// materials in the place of the class's once the teacher has approved it.
async fn for_pupil(
    state: &AppState,
    class_id: Uuid,
    design_id: Uuid,
    shared: &Value,
    headers: &HeaderMap,
) -> ApiResult<(Option<i16>, Option<Value>)> {
    let Some(seat) = seat_in(state, class_id, headers).await? else {
        return Ok((None, None));
    };
    let mut tx = db::tenant_tx(&state.db, seat.school_id).await?;
    let own =
        db::adapt::versions::of_seat(&mut tx, db::adapt::versions::Of::Lesson(design_id), seat.id)
            .await?
            .filter(|v| v.approved_at.is_some())
            .map(|v| with_version(shared, &v.materials));
    tx.commit().await?;
    Ok((Some(seat.number), own))
}

/// `GET /api/public/class/{code}/lessons/{id}`: the lesson (one more in its count of opens).
pub async fn lesson(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Path((code, id)): Path<(String, Uuid)>,
    Query(q): Query<LessonQuery>,
    headers: HeaderMap,
) -> ApiResult<Json<LessonPage>> {
    let c = class_of(&state, &ip, &code).await?;
    let mut tx = db::system_tx(&state.db).await?;
    let s = db::pupils::open(&mut tx, c.class_id, id, !q.preview && !q.again)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    let (pupil, own) = if state.config.adaptation && !q.preview {
        for_pupil(&state, c.class_id, id, &s.materials, &headers).await?
    } else {
        (None, None)
    };
    Ok(Json(LessonPage {
        topic: s.topic,
        date: s.date,
        own: own.is_some(),
        materials: own.unwrap_or(s.materials),
        adapts: state.config.adaptation,
        pupil,
    }))
}

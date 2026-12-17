//! Step A4 (the user, 2026-12-12: "a page per pupil: lessons opened, parts used, time, check
//! answers, homework points and grades, over time"): the report of one register number, read from
//! what Planer recorded each time it is opened. Its summary "jak się uczy" is in `report_ai.rs`; a
//! suggested change reaches the profile only when the teacher accepts it here.

use super::activity::CHECK_PART;
use super::guard;
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::homework::seat_works::{self, SeatWork};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use chrono::NaiveDate;
use db::adapt::activity::{self, Check, PartDay};
use db::adapt::profiles::{self, Profile};
use db::adapt::reports::{self, Lesson, Summary};
use domain::adapt::profile::{Choices, clean_needs};
use domain::adapt::report::{ReportCheck, ReportLesson, ReportPart, ReportWork, enough};
use domain::studio::ALL_KINDS;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
use uuid::Uuid;

/// One lesson of the report.
#[derive(Serialize)]
pub struct LessonView {
    /// Its design.
    pub design_id: Uuid,
    /// Date in the year plan.
    pub date: Option<NaiveDate>,
    /// Still shared with the class.
    pub shared: bool,
    /// The first day the pupil was there.
    pub first_day: NaiveDate,
    /// Days the pupil was there.
    pub days: usize,
    /// Topic, last day, parts, check, own version.
    #[serde(flatten)]
    pub lesson: ReportLesson,
}

/// Time of one day, all lessons together.
#[derive(Serialize)]
pub struct DayTime {
    /// Day.
    pub day: NaiveDate,
    /// Time.
    pub seconds: i64,
}

/// The report.
#[derive(Serialize)]
pub struct ReportView {
    /// Register number.
    pub number: i16,
    /// Zalecenia (codes).
    pub needs: Vec<String>,
    /// The teacher's note.
    pub note: String,
    /// The pupil's own choices.
    pub choices: Option<Choices>,
    /// Lessons, oldest first.
    pub lessons: Vec<LessonView>,
    /// Time by day.
    pub time: Vec<DayTime>,
    /// Homework and tests given to the class, oldest first.
    pub works: Vec<SeatWork>,
    /// The last summary.
    pub summary: Option<Summary>,
    /// Enough recorded for a summary.
    pub enough: bool,
    /// The teacher's assistant is their own chat (copy and paste the summary).
    pub chat: bool,
}

/// Everything a report is made of.
pub(super) struct Facts {
    pub school_id: Uuid,
    pub profile: Profile,
    pub lessons: Vec<LessonView>,
    pub time: Vec<DayTime>,
    pub works: Vec<SeatWork>,
}

impl Facts {
    /// The lessons as the assistant gets them.
    pub fn told(&self) -> Vec<ReportLesson> {
        self.lessons.iter().map(|l| l.lesson.clone()).collect()
    }

    /// The works as the assistant gets them.
    pub fn works_told(&self) -> Vec<ReportWork> {
        self.works
            .iter()
            .map(|w| ReportWork {
                title: w.title.clone(),
                state: w.state.to_string(),
                points: w.points.filter(|_| w.graded),
                max: w.max,
                // A draft the pupil has not seen yet is not a grade.
                mark: w.mark.clone().filter(|_| w.state == "returned"),
                feedback: w.feedback.clone().filter(|_| w.state == "returned"),
            })
            .collect()
    }
}

/// Where a part stands in a lesson: the kinds' own order, "Sprawdź, co potrafisz" last.
fn place(part: &str) -> usize {
    if part == CHECK_PART {
        return usize::MAX;
    }
    ALL_KINDS
        .iter()
        .position(|k| *k == part)
        .unwrap_or(usize::MAX - 1)
}

fn lesson(l: Lesson, rows: &[PartDay], checks: &[Check]) -> Option<LessonView> {
    let mine: Vec<&PartDay> = rows.iter().filter(|r| r.design_id == l.design_id).collect();
    let check = checks.iter().find(|c| c.design_id == l.design_id);
    let mut days: Vec<NaiveDate> = mine.iter().map(|r| r.day).collect();
    if days.is_empty() {
        days.extend(check.and_then(|c| c.right_at).map(|t| t.date_naive()));
    }
    days.sort_unstable();
    days.dedup();
    let mut sums: BTreeMap<usize, ReportPart> = BTreeMap::new();
    for r in &mine {
        let p = sums.entry(place(&r.part)).or_insert_with(|| ReportPart {
            part: r.part.clone(),
            seconds: 0,
            opens: 0,
        });
        p.seconds += r.seconds.max(0) as u32;
        p.opens += r.opens.max(0) as u32;
    }
    Some(LessonView {
        design_id: l.design_id,
        date: l.date,
        shared: l.shared,
        first_day: *days.first()?,
        days: days.len(),
        lesson: ReportLesson {
            topic: l.topic,
            day: *days.last()?,
            parts: sums.into_values().collect(),
            check: check.map(|c| ReportCheck {
                tries: c.tries.max(0) as u16,
                first_right: c.first_right,
                right: c.right_at.is_some(),
                ticked: c.ticked.max(0) as u16,
                items: c.items.max(0) as u16,
            }),
            own: l.own,
        },
    })
}

/// The pupil's facts; the class is the user's own and the number is in it.
pub(super) async fn facts(
    state: &AppState,
    cu: &CurrentUser,
    class_id: Uuid,
    number: i16,
) -> ApiResult<Facts> {
    let school_id = guard(state, cu, class_id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let seat = db::homework::seats::by_number(&mut tx, class_id, number)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let profile = profiles::of_seat(&mut tx, seat.id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let rows = activity::of_seat(&mut tx, seat.id).await?;
    let checks = activity::checks(&mut tx, seat.id).await?;
    let lessons = reports::lessons(&mut tx, seat.id).await?;
    tx.commit().await?;
    let mut by_day: BTreeMap<NaiveDate, i64> = BTreeMap::new();
    for r in &rows {
        *by_day.entry(r.day).or_default() += i64::from(r.seconds);
    }
    Ok(Facts {
        school_id,
        lessons: lessons
            .into_iter()
            .filter_map(|l| lesson(l, &rows, &checks))
            .collect(),
        time: by_day
            .into_iter()
            .map(|(day, seconds)| DayTime { day, seconds })
            .collect(),
        works: seat_works::of_seat(state, school_id, class_id, seat.id).await?,
        profile,
    })
}

/// The report as the page shows it.
pub(super) async fn view(
    state: &AppState,
    cu: &CurrentUser,
    f: Facts,
) -> ApiResult<Json<ReportView>> {
    let mut tx = db::tenant_tx(&state.db, f.school_id).await?;
    let summary = reports::summary(&mut tx, f.profile.seat_id, false).await?;
    let chat = crate::ai::is_chat(&mut tx, &state.config.kit_ai, f.school_id, cu.user.id).await?;
    tx.commit().await?;
    Ok(Json(ReportView {
        enough: enough(&f.told(), &f.works_told()),
        number: f.profile.number,
        needs: f.profile.needs,
        note: f.profile.note,
        choices: f.profile.choices,
        lessons: f.lessons,
        time: f.time,
        works: f.works,
        summary,
        chat,
    }))
}

/// `GET /api/classes/{id}/profiles/{number}/report`.
pub async fn get(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, number)): Path<(Uuid, i16)>,
) -> ApiResult<Json<ReportView>> {
    let f = facts(&state, &cu, class_id, number).await?;
    view(&state, &cu, f).await
}

/// The teacher's answer to a suggestion.
#[derive(Deserialize)]
pub struct Answer {
    /// Zalecenie (code).
    pub need: String,
    /// Change the profile, or leave it.
    pub accept: bool,
}

/// `POST /api/classes/{id}/profiles/{number}/report/suggestions` - "Dodaj do potrzeb" (or "Usuń z
/// potrzeb") and "Odrzuć". The note stays as it is.
pub async fn answer(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, number)): Path<(Uuid, i16)>,
    Json(req): Json<Answer>,
) -> ApiResult<Json<ReportView>> {
    let school_id = guard(&state, &cu, class_id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let seat = db::homework::seats::by_number(&mut tx, class_id, number)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let mut list = reports::summary(&mut tx, seat.id, true)
        .await?
        .ok_or(ApiError::NOT_FOUND)?
        .suggestions;
    let s = list
        .iter_mut()
        .find(|s| s.need == req.need && s.state == "open")
        .ok_or(ApiError::new(StatusCode::CONFLICT, "suggestion_answered"))?;
    s.state = if req.accept { "accepted" } else { "dismissed" }.into();
    if req.accept {
        let p = profiles::of_seat(&mut tx, seat.id)
            .await?
            .ok_or(ApiError::NOT_FOUND)?;
        let mut needs = p.needs;
        needs.retain(|n| *n != s.need);
        if s.change == "add" {
            needs.push(s.need.clone());
        }
        let needs = clean_needs(&needs).ok_or(ApiError::bad("invalid_needs"))?;
        profiles::set_needs(&mut tx, class_id, number, &needs, &p.note).await?;
        db::audit::record(
            &mut tx,
            Some(school_id),
            Some(cu.user.id),
            "pupil_profile_saved",
            json!({ "class_id": class_id, "number": number }),
        )
        .await?;
    }
    reports::set_suggestions(&mut tx, seat.id, &list).await?;
    tx.commit().await?;
    let f = facts(&state, &cu, class_id, number).await?;
    view(&state, &cu, f).await
}

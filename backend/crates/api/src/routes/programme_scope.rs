//! Phase 21 (plan I, the pilot teacher: "Na start: Utwórz nowy rozkład - Szkoła, Klasa, Przedmiot, Semestr,
//! Łączna liczba godzin, Zakres materiału (wpisywany przez nauczyciela), Dodatkowe założenia"):
//! the year plan made from the teacher's scope instead of a free prompt.
//!
//! The semester is a window of the class calendar (`domain::plan::semester`). The total hours
//! become the reserve - the semester's lessons minus the hours stay free at its end - so the
//! outline, its editor, approval and the lessons work as before. The scope and assumptions are
//! composed into the prompt the outline is made from, and kept to fill the form again.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::load_readable;
use crate::routes::plan_access::{check_reserve, reserve_max};
use crate::routes::programme_access::{lessons, total};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use chrono::NaiveDate;
use domain::ClassData;
use domain::plan::semester::{BRIEF_MAX, PlanBrief, SEMESTERS, has_days, window};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Phase 22: the most hours a plan without a timetable may have (as the import's topics).
pub const MAX_HOURS: u32 = 400;

/// The "Utwórz nowy rozkład" part of the programme request.
#[derive(Deserialize, Default)]
pub struct ScopeReq {
    /// `year` | `I` | `II`; the whole year when absent.
    #[serde(default)]
    semester: Option<String>,
    /// "Łączna liczba godzin"; every lesson of the semester when absent.
    #[serde(default)]
    hours: Option<u32>,
    /// "Zakres materiału" - present when the plan is made from the scope.
    #[serde(default)]
    scope: Option<String>,
    /// "Dodatkowe założenia".
    #[serde(default)]
    assumptions: Option<String>,
    /// Regenerate: the reserve kept, so the hours stay what they were.
    #[serde(skip)]
    kept_reserve: Option<u32>,
}

impl ScopeReq {
    /// The same plan again ("Utwórz ponownie"): its semester, and its scope and hours when it was
    /// made from a scope.
    pub fn again(p: &db::programmes::Programme) -> Self {
        let from_scope = !p.brief.scope.is_empty();
        Self {
            semester: Some(p.semester.clone()),
            scope: from_scope.then(|| p.brief.scope.clone()),
            assumptions: from_scope.then(|| p.brief.assumptions.clone()),
            kept_reserve: from_scope.then(|| u32::try_from(p.reserve).unwrap_or(0)),
            // Phase 22: a plan without a timetable keeps its hours.
            hours: p.hours.and_then(|h| u32::try_from(h).ok()),
        }
    }
}

/// What the programme is made from.
pub struct Resolved {
    prompt: String,
    reserve: i32,
    semester: String,
    brief: PlanBrief,
    /// Phase 22: the hours of a class without lessons in its calendar.
    hours: Option<i32>,
}

impl Resolved {
    /// For `db::programmes::reset`.
    pub fn as_db(&self) -> db::programmes::Start<'_> {
        db::programmes::Start {
            prompt: &self.prompt,
            reserve: self.reserve,
            semester: &self.semester,
            brief: &self.brief,
            hours: self.hours,
        }
    }
}

/// Check the request and work out the prompt and the reserve. Without a scope it is the free
/// prompt of before (and of the advanced view), with the reserve it sent.
pub fn resolve(
    class: &ClassData,
    prompt: &str,
    reserve: u32,
    req: &ScopeReq,
) -> ApiResult<Resolved> {
    let semester = req.semester.as_deref().unwrap_or("year");
    if !SEMESTERS.contains(&semester) || !has_days(&class.input.calendar, semester) {
        return Err(ApiError::bad("invalid_semester"));
    }
    // Phase 22: a class without lessons in its calendar plans in the hours the teacher gives
    // ("Liczba godzin w semestrze"); its lessons get numbers, and dates with a timetable.
    let undated = total(class, semester)? == 0;
    let slots = if undated {
        req.hours
            .filter(|h| (1..=MAX_HOURS).contains(h))
            .ok_or(ApiError::bad("calendar_no_lessons"))?
    } else {
        lessons(class, semester)?
    };
    let hours_kept = undated.then(|| i32::try_from(slots).unwrap_or(0));
    let Some(scope) = req.scope.as_deref().map(str::trim) else {
        if prompt.is_empty() || prompt.chars().count() > 4000 {
            return Err(ApiError::bad("invalid_prompt"));
        }
        check_reserve(reserve, reserve_max(false, slots))?;
        return Ok(Resolved {
            prompt: prompt.into(),
            reserve: i32::try_from(reserve).unwrap_or(0),
            semester: semester.into(),
            brief: PlanBrief::default(),
            hours: hours_kept,
        });
    };
    let assumptions = req.assumptions.as_deref().unwrap_or_default().trim();
    if scope.is_empty()
        || scope.chars().count() > BRIEF_MAX
        || assumptions.chars().count() > BRIEF_MAX
    {
        return Err(ApiError::bad("invalid_scope"));
    }
    let hours = req
        .hours
        .or(req.kept_reserve.map(|r| slots.saturating_sub(r)))
        .unwrap_or(slots);
    if hours == 0 || hours > slots {
        return Err(ApiError::bad("invalid_hours"));
    }
    // 2026-12-11: the reserve the hours leave is within `reserve_max` for a plan from hours, so
    // the outline editor can change it again (it is checked there with the same rule).
    check_reserve(slots - hours, reserve_max(true, slots))?;
    let brief = PlanBrief {
        scope: scope.into(),
        assumptions: assumptions.into(),
    };
    Ok(Resolved {
        prompt: compose(class, semester, hours, &brief),
        reserve: i32::try_from(slots - hours).unwrap_or(0),
        semester: semester.into(),
        brief,
        hours: hours_kept,
    })
}

/// The prompt of a plan made from the scope.
fn compose(class: &ClassData, semester: &str, hours: u32, brief: &PlanBrief) -> String {
    let (from, to) = window(&class.input.calendar, semester);
    let when = match semester {
        "I" => "semestr I",
        "II" => "semestr II",
        _ => "cały rok szkolny",
    };
    let mut s = format!(
        "Rozkład materiału na {when} ({} - {}). Liczba godzin lekcyjnych: {hours}.\nZakres materiału (od nauczyciela): {}",
        from.format("%d.%m.%Y"),
        to.format("%d.%m.%Y"),
        brief.scope
    );
    if !brief.assumptions.is_empty() {
        s.push_str(&format!(
            "\nDodatkowe założenia nauczyciela: {}",
            brief.assumptions
        ));
    }
    s
}

/// One semester the plan may cover.
#[derive(Serialize)]
pub struct SemesterInfo {
    code: &'static str,
    from: NaiveDate,
    to: NaiveDate,
    /// Lesson slots in the class calendar.
    lessons: u32,
}

/// `GET /api/classes/{id}/programme/semesters`: the whole year and both semesters with their
/// dates and lessons, for the form.
pub async fn semesters(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
) -> ApiResult<Json<Vec<SemesterInfo>>> {
    let class = load_readable(&state, &cu, class_id).await?;
    SEMESTERS
        .iter()
        // Phase 22: a semester the calendar ends before is not offered.
        .filter(|code| has_days(&class.input.calendar, code))
        .map(|code| {
            let (from, to) = window(&class.input.calendar, code);
            Ok(SemesterInfo {
                code,
                from,
                to,
                lessons: total(&class, code)?,
            })
        })
        .collect::<ApiResult<Vec<_>>>()
        .map(Json)
}

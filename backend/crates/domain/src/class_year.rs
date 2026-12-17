//! Phase 24 D (Phase 20 revision 2, item 15; the user, 2026-12-11): a class moved to the next
//! school year.
//!
//! The teacher keeps the class - its name, grade, subject, timetable and plan - for the new pupils
//! of the next school year. The new class gets that year's calendar: its dates and the pre-filled
//! breaks for the class's voivodeship, as a new class would. Days the teacher added (dyrektor
//! days, own breaks) and the dates of a zjazd plan belong to the old year, so they are left out;
//! the teacher enters the new ones. The class profile keeps its settings without the old pupils
//! (their number and needs).

use crate::ClassInput;
use crate::studio::ClassProfile;
use calendar::defaults::DefaultsReq;
use calendar::{CalendarError, CalendarInput, Pattern, defaults_for};

/// The school year after `id` ("2026/2027" -> "2027/2028").
pub fn next_school_year(id: &str) -> Option<String> {
    let (a, b) = id.split_once('/')?;
    let (a, b): (i32, i32) = (a.parse().ok()?, b.parse().ok()?);
    (b == a + 1).then(|| format!("{}/{}", a + 1, b + 1))
}

/// The class for the next school year; `UnknownSchoolYear` when Planer has no calendar for it.
pub fn next_year_input(old: &ClassInput) -> Result<ClassInput, CalendarError> {
    let year = next_school_year(&old.school_year).ok_or(CalendarError::UnknownSchoolYear)?;
    let def = defaults_for(&DefaultsReq {
        school_year: year.clone(),
        voivodeship: old.voivodeship.clone(),
        cohort: old.cohort,
        graduating: old.graduating,
        school_type: Some(old.school_type.clone()),
    })?;
    let pattern = match &old.calendar.pattern {
        Pattern::Weekly { per_weekday } => Pattern::Weekly {
            per_weekday: *per_weekday,
        },
        Pattern::Zjazd { .. } => Pattern::Zjazd {
            sessions: Vec::new(),
        },
    };
    Ok(ClassInput {
        school_year: year,
        calendar: CalendarInput {
            start: def.start,
            end: def.end,
            pattern,
            breaks: def.breaks,
        },
        ..old.clone()
    })
}

/// The class profile for the new pupils: the settings stay, the old pupils' number and needs not.
pub fn next_year_profile(old: &ClassProfile) -> ClassProfile {
    ClassProfile {
        students_count: None,
        needs_note: None,
        ..old.clone()
    }
}

#[cfg(test)]
#[path = "class_year_tests.rs"]
mod tests;

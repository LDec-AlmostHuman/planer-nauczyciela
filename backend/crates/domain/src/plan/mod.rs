//! Year plan 2.0 (Phase 10): lesson requirement tags, lost slots and the available slots lessons
//! are laid on (reflow), the requirement map and the diff between podstawa versions.

pub mod blocks;
pub mod curriculum;
pub mod dzialy;
pub mod map;
pub mod official;
pub mod readings;
pub mod reflow;
pub mod relink;
pub mod scale;
pub mod semester;
pub mod slots;

use calendar::Schedule;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// Stages of working with a requirement.
pub const STAGES: [&str; 3] = ["introduce", "practice", "check"];

/// Requirement a lesson works on (code from the podstawa when known).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LessonRequirement {
    /// Requirement code, e.g. "I.1.2", when known.
    #[serde(default)]
    pub code: Option<String>,
    /// Requirement text.
    pub text: String,
    /// introduce | practice | check
    pub stage: String,
}

/// A calendar slot where the planned lesson did not take place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LostSlot {
    /// Date.
    pub date: NaiveDate,
    /// Occurrence of the slot within that day (1-based).
    pub n: u8,
    /// Why (trip, absence, school event).
    #[serde(default)]
    pub reason: String,
}

/// A slot a lesson can be laid on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanSlot {
    /// Teaching period (week / zjazd) index; 0 without a date.
    pub period: u32,
    /// Date; none in a plan without a timetable (Phase 22), where lessons have numbers only.
    pub date: Option<NaiveDate>,
    /// Occurrence within the day.
    pub n: u8,
}

impl PlanSlot {
    /// An hour of a plan without a timetable, or a lesson the calendar has no room for.
    pub const UNDATED: PlanSlot = PlanSlot {
        period: 0,
        date: None,
        n: 0,
    };
}

/// Every calendar slot with its occurrence within the day.
pub fn all_slots(schedule: &Schedule) -> Vec<PlanSlot> {
    let mut out: Vec<PlanSlot> = Vec::new();
    for p in &schedule.periods {
        for s in &p.slots {
            let n = out.iter().filter(|x| x.date == Some(s.date)).count() as u8 + 1;
            out.push(PlanSlot {
                period: p.index,
                date: Some(s.date),
                n,
            });
        }
    }
    out
}

/// Calendar slots minus lost slots, in order.
pub fn available_slots(schedule: &Schedule, lost: &[LostSlot]) -> Vec<PlanSlot> {
    all_slots(schedule)
        .into_iter()
        .filter(|s| !lost.iter().any(|l| s.date == Some(l.date) && l.n == s.n))
        .collect()
}

/// Validate requirement tags of a lesson (count, lengths, stage).
pub fn valid_requirements(list: &[LessonRequirement]) -> bool {
    list.len() <= 6
        && list.iter().all(|r| {
            !r.text.trim().is_empty()
                && r.text.chars().count() <= 300
                && r.code
                    .as_deref()
                    .is_none_or(|c| !c.trim().is_empty() && c.chars().count() <= 30)
                && STAGES.contains(&r.stage.as_str())
        })
}

#[cfg(test)]
mod tests;

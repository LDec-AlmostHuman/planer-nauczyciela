//! Calendar input and output types (mirrored in the frontend `types.ts`).

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// Kind of a day or range without lessons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BreakKind {
    /// Christmas break.
    Christmas,
    /// Ferie zimowe.
    Ferie,
    /// Spring (Easter) break.
    Easter,
    /// Public holiday.
    Holiday,
    /// Day off set by the dyrektor.
    Dyrektor,
    /// Anything else entered by the teacher.
    Custom,
}

/// A break: inclusive date range.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Break {
    /// First day.
    pub from: NaiveDate,
    /// Last day (inclusive).
    pub to: NaiveDate,
    /// Kind.
    pub kind: BreakKind,
    /// Holiday code (e.g. "nov11") for translated labels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Free-text label for custom breaks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

impl Break {
    /// True when `d` lies inside the break.
    pub fn contains(&self, d: NaiveDate) -> bool {
        self.from <= d && d <= self.to
    }
}

/// One zjazd day with its number of lesson hours.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    /// Date.
    pub date: NaiveDate,
    /// Lesson hours on that day.
    pub hours: u8,
}

/// How lessons are distributed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Pattern {
    /// Lessons per weekday, Monday first.
    Weekly {
        /// Lesson count Mon..Sun.
        per_weekday: [u8; 7],
    },
    /// Zjazdy (extramural): explicit days with hours.
    Zjazd {
        /// Session days.
        sessions: Vec<Session>,
    },
}

/// Everything the teacher entered for the calendar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarInput {
    /// First day of classes.
    pub start: NaiveDate,
    /// Last day of classes (inclusive).
    pub end: NaiveDate,
    /// Lesson pattern.
    pub pattern: Pattern,
    /// Breaks and days off.
    #[serde(default)]
    pub breaks: Vec<Break>,
}

/// One lesson slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Slot {
    /// Global lesson number, 1-based.
    pub seq: u32,
    /// Lesson number inside its period, 1-based.
    pub n: u32,
    /// Date.
    pub date: NaiveDate,
}

/// Period kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PeriodKind {
    /// Teaching week.
    Week,
    /// Zjazd.
    Zjazd,
}

/// A teaching week or zjazd.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Period {
    /// 1-based index (W1 / Z1).
    pub index: u32,
    /// Kind.
    pub kind: PeriodKind,
    /// First day of the period (Monday for weeks).
    pub start: NaiveDate,
    /// Last day of the period.
    pub end: NaiveDate,
    /// Lesson slots.
    pub slots: Vec<Slot>,
}

/// A lesson day that was dropped because of a break.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Skipped {
    /// Date.
    pub date: NaiveDate,
    /// Why.
    pub kind: BreakKind,
}

/// Engine output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Schedule {
    /// Teaching periods in order.
    pub periods: Vec<Period>,
    /// Number of lesson slots.
    pub total_slots: u32,
    /// Number of teaching periods.
    pub teaching_periods: u32,
    /// Calendar weeks touched by the range.
    pub calendar_weeks: u32,
    /// Lesson days dropped because of breaks.
    pub skipped: Vec<Skipped>,
}

//! Generation task and result types exchanged between the portal and the gateway.
//! Prompts are NOT here - they live only in the gateway (`pipeline` crate).

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// Class facts the generator needs (codes; no personal data).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassContext {
    /// Subject code.
    pub subject: String,
    /// Phase 21: the teacher's own name of the subject (PII-scrubbed); the prompts prefer it.
    #[serde(default)]
    pub subject_name: Option<String>,
    /// School type code.
    pub school_type: String,
    /// Form of study code.
    pub study_form: String,
    /// Grade.
    pub grade: u8,
    /// Qualification code.
    pub qualification: Option<String>,
    /// Free-text profile (PII-scrubbed).
    pub profile: Option<String>,
    /// School year id.
    pub school_year: String,
    /// Graduating class.
    pub graduating: bool,
    /// First lesson date.
    pub first_date: NaiveDate,
    /// Last lesson date.
    pub last_date: NaiveDate,
    /// Period index (W/Z number) of every lesson slot, in seq order (len = total lessons).
    pub slot_periods: Vec<u32>,
    /// Weeks (`week`) or zjazdy (`zjazd`).
    pub period_kind: String,
    /// Class profile code (Phase 16), e.g. `medyczny`.
    #[serde(default)]
    pub profile_kind: Option<String>,
    /// Extended scope (zakres rozszerzony) of the subject.
    #[serde(default)]
    pub extended: bool,
    /// The teacher sets homework (off by default).
    #[serde(default)]
    pub homework: bool,
    /// The class's part of the podstawa it follows (2026-11-10), in code order; empty when none
    /// is loaded. The prompts list it and the codes must come from it.
    #[serde(default)]
    pub podstawa: Vec<crate::plan::curriculum::OfficialRequirement>,
    /// Phase 25: the document's official headings - a long list is narrowed in the prompts to
    /// them and the requirements nearest the task (`pipeline::prompts_podstawa`).
    #[serde(default)]
    pub podstawa_sections: Vec<crate::plan::curriculum::Section>,
    /// Phase 25 B3 (2026-12-12): the class's part of the podstawa's reading lists - the lessons
    /// step suggests texts from them (`reading`), the obligatory ones first.
    #[serde(default)]
    pub podstawa_readings: Vec<crate::plan::readings::ReadingGroup>,
    /// Phase 25 B4 (2026-12-12): `podstawa` is narrowed to the działy the teacher chose for this
    /// school year - the plan covers them all, not "its part" of a long podstawa.
    #[serde(default)]
    pub podstawa_this_year: bool,
}

impl ClassContext {
    /// Number of lesson slots.
    pub fn total(&self) -> u32 {
        self.slot_periods.len() as u32
    }
}

/// Milestone of a unit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Milestone {
    /// test | project | mock_exam | presentation
    pub kind: String,
    /// Title.
    pub title: String,
}

/// A unit (dział) of the year outline with its slot range.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unit {
    /// 1-based index.
    pub index: u32,
    /// Title.
    pub title: String,
    /// Number of lessons.
    pub lessons: u32,
    /// Goals.
    #[serde(default)]
    pub goals: Vec<String>,
    /// Optional milestone at the end of the unit.
    #[serde(default)]
    pub milestone: Option<Milestone>,
    /// First lesson seq.
    #[serde(default)]
    pub from_seq: u32,
    /// Last lesson seq.
    #[serde(default)]
    pub to_seq: u32,
    /// First period index.
    #[serde(default)]
    pub from_period: u32,
    /// Last period index.
    #[serde(default)]
    pub to_period: u32,
}

/// Year outline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outline {
    /// Short description of the plan.
    pub summary: String,
    /// Units in order.
    pub units: Vec<Unit>,
}

/// Outline task.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutlineTask {
    /// Class facts.
    pub context: ClassContext,
    /// Teacher's prompt (PII-scrubbed).
    pub prompt: String,
}

/// Lessons task for one unit.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LessonsTask {
    /// Class facts.
    pub context: ClassContext,
    /// Teacher's prompt (PII-scrubbed).
    pub prompt: String,
    /// Full outline (for continuity).
    pub outline: Outline,
    /// Index of the unit to generate.
    pub unit_index: u32,
    /// Phase 17: topics fixed by the teacher's imported rozkład (fill the lessons, keep these);
    /// empty = the AI chooses the topics.
    #[serde(default)]
    pub topics: Vec<String>,
    /// Phase 22 (C3): with `topics`, which of them continue the topic before (hour 2..N of a
    /// topic of several hours).
    #[serde(default)]
    pub conts: Vec<bool>,
}

/// Phase 25 B6 (2026-12-12; the user: "Drop, offer the map"): the podstawa's requirements
/// matched to a dział's lessons as they are - a plan moved to the next school year onto the new
/// primary text lost its old codes (the same codes name other requirements there). The answer is
/// a `LessonsResult` with the same lessons and their `requirements`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequirementsTask {
    /// Class facts, with the podstawa the requirements come from.
    pub context: ClassContext,
    /// Full outline (the dział's title and goals).
    pub outline: Outline,
    /// Index of the dział.
    pub unit_index: u32,
    /// The dział's lessons, in order.
    pub lessons: Vec<LessonDraft>,
}

/// One generated lesson.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LessonDraft {
    /// Topic.
    pub topic: String,
    /// Learning objectives.
    #[serde(default)]
    pub objectives: Vec<String>,
    /// Course of the lesson.
    #[serde(default)]
    pub activities: String,
    /// Homework, if any.
    #[serde(default)]
    pub homework: Option<String>,
    /// Set reading code (catalog), if the lesson is about one.
    #[serde(default)]
    pub reading: Option<String>,
    /// Requirements the lesson works on, with the stage (Phase 10 requirement map).
    #[serde(default)]
    pub requirements: Vec<crate::plan::LessonRequirement>,
    /// References to culture and pop culture (Phase 16, the pilot teacher), e.g. "Bohater romantyczny w
    /// popkulturze: Batman, Frodo".
    #[serde(default)]
    pub culture_refs: Vec<String>,
    /// Phase 22 (C3): continues the topic of the lesson before (hour 2..N of a topic).
    #[serde(default)]
    pub continues: bool,
}

/// Token usage of a task.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    /// Input tokens.
    pub input_tokens: u64,
    /// Output tokens.
    pub output_tokens: u64,
}

/// Gateway response for an outline task.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutlineResult {
    /// Outline with slot ranges assigned.
    pub outline: Outline,
    /// Usage.
    pub usage: Usage,
}

/// Gateway response for a lessons task.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LessonsResult {
    /// Exactly `unit.lessons` lessons.
    pub lessons: Vec<LessonDraft>,
    /// Usage.
    pub usage: Usage,
}

mod ranges;
pub use ranges::assign_ranges;

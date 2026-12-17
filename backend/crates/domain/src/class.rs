//! A class (group of students) taught by one teacher, with its calendar input.

use calendar::CalendarInput;
use calendar::defaults::Cohort;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Data entered by the teacher.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassInput {
    /// Class name, e.g. "4TR".
    pub name: String,
    /// Subject code.
    pub subject: String,
    /// Phase 21: the subject as the teacher names it (e.g. "Kampanie reklamowe"); `subject` stays
    /// the catalog code the podstawa is found by.
    #[serde(default)]
    pub subject_name: Option<String>,
    /// School type code.
    pub school_type: String,
    /// Form of study code.
    pub study_form: String,
    /// Grade (1-8).
    pub grade: u8,
    /// Free-text profile.
    #[serde(default)]
    pub profile: Option<String>,
    /// Vocational qualification code, or the teacher's own name of it (Phase 24 B, "inna").
    #[serde(default)]
    pub qualification: Option<String>,
    /// Phase 25 stage 3b (2026-12-11): the official variant of the subject's podstawa
    /// ("Wariant": język obcy nowożytny III.1, III.DJ, III.2.0 or III.2; łaciński from the start
    /// or continued) - `catalog::variants`; none for a subject without variants.
    #[serde(default)]
    pub variant: Option<String>,
    /// Voivodeship code.
    pub voivodeship: String,
    /// School year id, e.g. "2026/2027".
    pub school_year: String,
    /// Cohort.
    pub cohort: Cohort,
    /// Graduating class.
    #[serde(default)]
    pub graduating: bool,
    /// Curriculum version (podstawa programowa) for this cohort.
    #[serde(default)]
    pub curriculum_version: Option<String>,
    /// Dates, lesson pattern and breaks.
    pub calendar: CalendarInput,
    /// Phase 24 E: the real school of the class ("Szkoła"), printed on its documents in place of
    /// the licence's name; a teacher on an individual licence may teach in several schools.
    #[serde(default)]
    pub school_name: Option<String>,
}

/// A stored class.
#[derive(Debug, Clone, Serialize)]
pub struct ClassData {
    /// Id.
    pub id: Uuid,
    /// Owning teacher.
    pub teacher_id: Uuid,
    /// Teacher's display name.
    pub teacher_name: String,
    /// Entered data.
    #[serde(flatten)]
    pub input: ClassInput,
    /// Created.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
    /// Demo only: fictional student names of the showcase class (never set for real classes).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub demo_roster: Option<Vec<String>>,
    /// Anonymous class profile for the lesson studio (`profile` above is the subject profile).
    pub studio_profile: Option<crate::studio::ClassProfile>,
    /// Phase 24 D: this class's copy for the next school year, when one was made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_year: Option<NextYear>,
    /// Phase 24 D: archived - left out of the lists and the pickers, shown under "Archiwum".
    pub archived: bool,
    /// Phase 25 B4 (2026-12-12): the działy of its podstawa the class covers this school year
    /// (none: every dział). Served by `/api/classes/{id}/dzialy`, which knows the document.
    #[serde(skip)]
    pub dzialy: Option<crate::plan::dzialy::ChosenDzialy>,
}

/// Phase 24 D: the copy of a class for the next school year.
#[derive(Debug, Clone, Serialize)]
pub struct NextYear {
    /// The new class.
    pub id: Uuid,
    /// Its school year.
    pub school_year: String,
    /// The old class still shows the notice about it (until "Zostaw").
    pub notice: bool,
}

/// List entry with computed counts.
#[derive(Debug, Clone, Serialize)]
pub struct ClassSummary {
    /// Id.
    pub id: Uuid,
    /// Name.
    pub name: String,
    /// Subject code.
    pub subject: String,
    /// Phase 21: the teacher's own name of the subject.
    pub subject_name: Option<String>,
    /// Phase 21: the free-text profile, offered again when the next class is added.
    pub profile: Option<String>,
    /// School type code.
    pub school_type: String,
    /// Grade.
    pub grade: u8,
    /// School year.
    pub school_year: String,
    /// Teacher's display name.
    pub teacher_name: String,
    /// Lesson slots.
    pub total_slots: u32,
    /// Teaching weeks or zjazdy.
    pub teaching_periods: u32,
    /// Phase 24 D: archived (pickers leave it out).
    pub archived: bool,
    /// Phase 24 E: the class's school (the class list groups by it).
    pub school_name: Option<String>,
}

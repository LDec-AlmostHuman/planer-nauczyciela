//! Lesson design: what the teacher asks for and what the AI proposes.

use serde::{Deserialize, Serialize};

/// Anonymous class profile (no student names - see compliance register CR-01).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassProfile {
    /// Number of students.
    #[serde(default)]
    pub students_count: Option<u16>,
    /// Typical lesson length in minutes.
    #[serde(default)]
    pub lesson_minutes: Option<u16>,
    /// Available equipment codes (projector, computers, internet, interactive_board, phones_allowed).
    #[serde(default)]
    pub equipment: Vec<String>,
    /// Anonymous needs, e.g. "3 osoby potrzebują krótszych poleceń".
    #[serde(default)]
    pub needs_note: Option<String>,
    /// Class profile (Phase 16, the pilot teacher): one of `PROFILE_KINDS`, e.g. `medyczny`; AI adapts the
    /// scope and examples to it.
    #[serde(default)]
    pub profile_kind: Option<String>,
    /// The subject is taught in the extended scope (zakres rozszerzony) in this class.
    #[serde(default)]
    pub extended: bool,
    /// The teacher sets homework (off by default - the pilot teacher: most teachers no longer do).
    #[serde(default)]
    pub homework: bool,
}

/// Class profile codes (Phase 16); labels live in the frontend translations and `catalog::pl`.
pub const PROFILE_KINDS: [&str; 9] = [
    "ogolny",
    "humanistyczny",
    "matematyczno_fizyczny",
    "medyczny",
    "spoleczny",
    "jezykowy",
    "informatyczny",
    "artystyczny",
    "sportowy",
];

/// Optional settings from the collapsed "Dostosuj" section.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesignSettings {
    /// Preferred lesson form (`auto` when empty). Phase 24 A: read from lessons saved before -
    /// [`super::taxonomy::normalize`] moves it into `method`; never written any more.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<String>,
    /// none | questions | kartkowka | sprawdzian (Phase 24 A: `project` became a method)
    #[serde(default)]
    pub check_type: Option<String>,
    /// Preferred exercise types.
    #[serde(default)]
    pub exercise_types: Vec<String>,
    /// Materials to create (scenario, presentation, worksheet, vademecum, quiz).
    #[serde(default)]
    pub pack_scope: Vec<String>,
    /// Phase 20 (the pilot teacher: the worksheet was too easy for 18-19-year-olds): `easier` | `standard` |
    /// `harder`; empty or `auto` lets the class's age and stage decide. Phase 21: `basic` |
    /// `standard` | `advanced` (the pilot teacher's levels); the older codes still read.
    #[serde(default)]
    pub difficulty: Option<String>,
    /// Phase 21 (the pilot teacher): teaching method - one of [`super::taxonomy::METHODS`] (Phase 24 A: his
    /// list and the former lesson forms in one), or the teacher's own method as text.
    #[serde(default)]
    pub method: Option<String>,
    /// Phase 27 (the pilot teacher's test 3: "Nie prosiłem o to, więc byłem zaskoczony"): the teacher wants
    /// references to culture and pop culture; off unless ticked or asked for in words.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub culture: bool,
    /// Phase 21 (the pilot teacher: "wybierz wzór"): the wzór of each material, by kind.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub styles: super::styles::Styles,
}

/// Teacher's request (steps 1-2 of the wizard).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesignInput {
    /// Class (profile and curriculum context) - `None` for a quick lesson.
    #[serde(default)]
    pub class_id: Option<uuid::Uuid>,
    /// Year-plan lesson this design prepares.
    #[serde(default)]
    pub lesson_id: Option<uuid::Uuid>,
    /// Quick lesson only: subject, school type, grade and profile.
    #[serde(default)]
    pub subject: Option<String>,
    /// Quick lesson only: school type code.
    #[serde(default)]
    pub school_type: Option<String>,
    /// Quick lesson only: grade.
    #[serde(default)]
    pub grade: Option<u8>,
    /// Quick lesson only: profile.
    #[serde(default)]
    pub profile: Option<ClassProfile>,
    /// Topic.
    pub topic: String,
    /// Lesson length in minutes.
    pub duration: u16,
    /// own_idea | options | with_students
    pub start_mode: String,
    /// new | basics | apply | revise | check
    pub knowledge_level: String,
    /// only_mine | suggest
    pub sources_mode: String,
    /// Teacher's sources from the library.
    #[serde(default)]
    pub source_ids: Vec<uuid::Uuid>,
    /// Settings.
    #[serde(default)]
    pub settings: DesignSettings,
    /// Free notes / own idea.
    #[serde(default)]
    pub notes: String,
    /// Summary of the students' answers (Phase 11, CR-04) - set by the portal only.
    #[serde(default)]
    pub student_input: Option<StudentInput>,
    /// Phase 21: the assistant's questions before the proposal and the teacher's answers - set
    /// by the portal only.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clarifications: Vec<Clarification>,
}

impl DesignInput {
    /// Phase 27: the lesson may refer to culture and pop culture - ticked, or asked for in the
    /// teacher's own words.
    pub fn wants_culture(&self) -> bool {
        self.settings.culture
            || super::asks::culture(&self.notes)
            || self
                .clarifications
                .iter()
                .any(|c| super::asks::culture(&c.answer))
    }
}

/// Phase 21 (the user: "loop of questions before the first prompt"; the pilot teacher: the assistant should
/// ask what it needs): one question the assistant asked before the proposal, and the teacher's
/// answer - empty when the teacher skipped it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clarification {
    /// The question.
    pub question: String,
    /// The teacher's answer (PII-scrubbed before it reaches the gateway).
    #[serde(default)]
    pub answer: String,
}

/// Count of one agreed option.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Count {
    /// Option label.
    pub label: String,
    /// Number of students who chose it.
    pub count: u32,
}

/// What the students said (anonymous summary; hidden answers left out).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StudentInput {
    /// Number of answers.
    pub responses: u32,
    /// Students' questions and examples (PII-scrubbed).
    #[serde(default)]
    pub questions: Vec<String>,
    /// Agreed options with counts.
    #[serde(default)]
    pub options: Vec<Count>,
    /// "What helps me learn" preference codes with counts.
    #[serde(default)]
    pub preferences: Vec<PreferenceCount>,
}

/// Count of one "what helps me learn" preference (code, translated in the UI and the prompt).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreferenceCount {
    /// Preference code.
    pub code: String,
    /// Number of students who chose it.
    pub count: u32,
}

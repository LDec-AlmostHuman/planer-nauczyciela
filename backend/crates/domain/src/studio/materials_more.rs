//! Phase 21 (the pilot teacher's nine materials, "Cyfrowa pracownia nauczyciela"): content shapes of the
//! kinds added after the first pack - the pupils' note, the test (sprawdzian), the exit ticket
//! and the spreadsheet. The answer key has no content of its own: it is built from the answers
//! of the worksheet, the quiz and the test. Mirrored in the frontend `studio-content-types.ts`.

use super::materials::{QuizVariant, VademecumItem};
use serde::{Deserialize, Serialize};

/// Part of the pupils' note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteSection {
    /// Heading.
    pub title: String,
    /// Phase 22 (the pilot teacher's "Teoria", 1000-1400 words): the explanation in full sentences,
    /// paragraphs separated by an empty line; empty in short notes and older ones.
    #[serde(default)]
    pub text: String,
    /// Short points to write down.
    #[serde(default)]
    pub points: Vec<String>,
}

/// "Notatka dla ucznia": what the pupils keep after the lesson.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    /// Title.
    pub title: String,
    /// Sections.
    pub sections: Vec<NoteSection>,
    /// Terms with explanations (the "słowniczek" wzór makes this the main part).
    #[serde(default)]
    pub terms: Vec<VademecumItem>,
    /// "Zapamiętaj" - the few things that matter most.
    #[serde(default)]
    pub remember: Vec<String>,
}

/// One step of the grading scale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GradeStep {
    /// Grade as written in the school, e.g. "bardzo dobry (5)".
    pub grade: String,
    /// Lowest share of the points for this grade, in percent.
    pub from_percent: u8,
}

/// "Sprawdzian": groups A and B with points per task and the grading scale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Test {
    /// Title.
    pub title: String,
    /// Minutes.
    pub minutes: u16,
    /// Groups (A / B), each with its tasks.
    pub variants: Vec<QuizVariant>,
    /// Grading scale, highest grade first.
    pub scale: Vec<GradeStep>,
}

/// One prompt of the exit ticket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExitPrompt {
    /// The prompt.
    pub text: String,
    /// open | scale | choice
    #[serde(default)]
    pub kind: String,
    /// Options of a choice or scale prompt.
    #[serde(default)]
    pub options: Vec<String>,
}

/// "Bilet wyjścia": 2-4 short prompts at the end of the lesson, several tickets per page.
/// Phase 22 (the pilot teacher's "Powtórka"): with a self-check list and one check question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExitTicket {
    /// Title.
    pub title: String,
    /// Prompts.
    pub prompts: Vec<ExitPrompt>,
    /// "Czy potrafię...?" - what the pupils tick off on their own.
    #[serde(default)]
    pub checklist: Vec<String>,
    /// The check question with a hint and feedback (absent in older tickets).
    #[serde(default)]
    pub check: Option<super::materials_pack::CheckQuestion>,
}

/// One sheet of the spreadsheet: the first row holds the column names. A cell that starts with
/// "=" is a formula (English function names, comma between arguments): empty in the pupils'
/// file, filled in the teacher's key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SheetData {
    /// Sheet name (at most 31 characters).
    pub name: String,
    /// Rows of cells.
    pub rows: Vec<Vec<String>>,
}

/// "Arkusz kalkulacyjny": data for the pupils to work on and what they are to compute.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spreadsheet {
    /// Title.
    pub title: String,
    /// What the pupils do, step by step.
    pub tasks: Vec<String>,
    /// Sheets.
    pub sheets: Vec<SheetData>,
}

/// "Klucz odpowiedzi": built from the answers of the materials that have them, never generated
/// or stored - it always matches them. Phase 22: also the case study, the adapted version's
/// tasks and the review's check question.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerKey {
    /// The worksheet, if in the pack.
    #[serde(default)]
    pub worksheet: Option<super::materials::Worksheet>,
    /// The quiz, if in the pack.
    #[serde(default)]
    pub quiz: Option<super::materials::Quiz>,
    /// The test, if in the pack.
    #[serde(default)]
    pub test: Option<Test>,
    /// The examples (their case study), if in the pack.
    #[serde(default)]
    pub examples: Option<super::materials_pack::Examples>,
    /// The adapted version, if in the pack.
    #[serde(default)]
    pub adapted: Option<super::materials_pack::Adapted>,
    /// The review's check question, if the exit ticket has one.
    #[serde(default)]
    pub check: Option<super::materials_pack::CheckQuestion>,
}

/// The materials the answer key takes answers from.
pub const KEY_SOURCES: [&str; 6] = [
    "worksheet",
    "quiz",
    "test",
    "examples",
    "adapted",
    "exit_ticket",
];

impl AnswerKey {
    /// From the pack's materials, (kind, content); a material of the wrong shape is left out.
    pub fn from_materials(materials: &[(String, serde_json::Value)]) -> Self {
        let get = |k: &str| {
            materials
                .iter()
                .find(|(kind, _)| kind == k)
                .map(|(_, c)| c.clone())
        };
        Self {
            worksheet: get("worksheet").and_then(|c| serde_json::from_value(c).ok()),
            quiz: get("quiz").and_then(|c| serde_json::from_value(c).ok()),
            test: get("test").and_then(|c| serde_json::from_value(c).ok()),
            examples: get("examples").and_then(|c| serde_json::from_value(c).ok()),
            adapted: get("adapted").and_then(|c| serde_json::from_value(c).ok()),
            check: get("exit_ticket")
                .and_then(|c| serde_json::from_value::<ExitTicket>(c).ok())
                .and_then(|t| t.check),
        }
    }

    /// Nothing to put in the key.
    pub fn is_empty(&self) -> bool {
        self.worksheet.is_none()
            && self.quiz.is_none()
            && self.test.is_none()
            && self.examples.is_none()
            && self.adapted.is_none()
            && self.check.is_none()
    }
}

impl Test {
    /// Lowest points for each grade of the scale in a group worth `total` points.
    pub fn thresholds(&self, total: u32) -> Vec<(String, u32)> {
        self.scale
            .iter()
            .map(|s| {
                (
                    s.grade.clone(),
                    (total * u32::from(s.from_percent)).div_ceil(100),
                )
            })
            .collect()
    }
}

//! Material content shapes (mirrored in the frontend `studio-types.ts`). Gateway task types are
//! in `tasks.rs`.

use serde::{Deserialize, Serialize};

/// Step of the teacher scenario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScenarioStep {
    /// Phase of the lesson: `intro` (wprowadzająca), `main` (realizacyjna), `summary`
    /// (podsumowująca); empty in older scenarios.
    #[serde(default)]
    pub phase: String,
    /// Minutes.
    pub minutes: u16,
    /// Title.
    pub title: String,
    /// What the teacher does / says.
    pub teacher: String,
    /// Explanation to give.
    #[serde(default)]
    pub explanation: String,
    /// Expected student answers.
    #[serde(default)]
    pub expected_answers: Vec<String>,
    /// Typical mistakes.
    #[serde(default)]
    pub typical_mistakes: Vec<String>,
    /// How to help.
    #[serde(default)]
    pub help: Vec<String>,
    /// Items of other materials used in this step, e.g. `worksheet/tasks/1` (Phase 09 links).
    #[serde(default)]
    pub refs: Vec<String>,
}

/// Teacher scenario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scenario {
    /// Objectives.
    pub objectives: Vec<String>,
    /// Phase 17 (standard Polish scenario, the pilot teacher's sample): goals in the pupils' words
    /// ("Poznam...", "Dowiem się...", "Wyjaśnię..."), methods, forms of work, teaching aids.
    #[serde(default)]
    pub student_goals: Vec<String>,
    /// Metody pracy (e.g. pogadanka, praca z tekstem).
    #[serde(default)]
    pub methods: Vec<String>,
    /// Formy pracy (indywidualna, grupowa, zbiorowa).
    #[serde(default)]
    pub forms: Vec<String>,
    /// Środki dydaktyczne.
    #[serde(default)]
    pub aids: Vec<String>,
    /// Knowledge students should bring.
    #[serde(default)]
    pub prior_knowledge: String,
    /// Steps.
    pub steps: Vec<ScenarioStep>,
    /// Closure.
    #[serde(default)]
    pub closure: String,
}

/// Slide.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slide {
    /// Title.
    pub title: String,
    /// Bullets.
    #[serde(default)]
    pub bullets: Vec<String>,
    /// Concrete example.
    #[serde(default)]
    pub example: Option<String>,
    /// Speaker notes.
    #[serde(default)]
    pub notes: Option<String>,
    /// Items of other materials shown on this slide, e.g. `quiz/variants/0/questions/2`.
    #[serde(default)]
    pub refs: Vec<String>,
}

/// Presentation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Presentation {
    /// Slides.
    pub slides: Vec<Slide>,
}

/// Worksheet task (worked / guided / independent).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorksheetTask {
    /// worked | guided | independent
    pub kind: String,
    /// Instruction.
    pub instruction: String,
    /// Solution steps (worked example) or scaffolding steps.
    #[serde(default)]
    pub steps: Vec<String>,
    /// Hints.
    #[serde(default)]
    pub hints: Vec<String>,
    /// Answer (teacher key).
    #[serde(default)]
    pub answer: String,
    /// Lines left for the answer and correction.
    #[serde(default)]
    pub lines: u8,
    /// Phase 22 (the pilot teacher's worksheet): part `A` (podstawy), `B` (zastosowanie) or `C`
    /// (rozszerzenie lub praca domowa); empty in older worksheets.
    #[serde(default)]
    pub part: String,
    /// Minutes planned for the task (0: not given).
    #[serde(default)]
    pub minutes: u16,
    /// Points (0: not given).
    #[serde(default)]
    pub points: u8,
}

/// Worksheet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Worksheet {
    /// Title.
    pub title: String,
    /// Tasks.
    pub tasks: Vec<WorksheetTask>,
}

/// Vademecum entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VademecumItem {
    /// Term, process or formula.
    pub term: String,
    /// Explanation.
    pub explanation: String,
    /// Example.
    #[serde(default)]
    pub example: Option<String>,
}

/// Vademecum section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VademecumSection {
    /// Title.
    pub title: String,
    /// Items.
    pub items: Vec<VademecumItem>,
}

/// Vademecum (max two pages).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vademecum {
    /// Title.
    pub title: String,
    /// Sections.
    pub sections: Vec<VademecumSection>,
}

/// Quiz question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuizQuestion {
    /// Question.
    pub text: String,
    /// open | choice | calc
    pub kind: String,
    /// Options for choice questions.
    #[serde(default)]
    pub options: Vec<String>,
    /// Points.
    pub points: u8,
    /// Answer (teacher key).
    pub answer: String,
}

/// Quiz variant (group A / B).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuizVariant {
    /// "A" or "B".
    pub name: String,
    /// Questions.
    pub questions: Vec<QuizQuestion>,
}

/// Kartkówka / check of knowledge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quiz {
    /// Title.
    pub title: String,
    /// Minutes.
    pub minutes: u16,
    /// Variants.
    pub variants: Vec<QuizVariant>,
    /// Grading rule.
    #[serde(default)]
    pub grading: String,
}

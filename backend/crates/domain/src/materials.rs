//! Unit materials: student pack content, plan wynikowy requirements and the support
//! ("korepetycje") part. Exchanged between portal and gateway; prompts live in the gateway.

use crate::generation::{ClassContext, Outline, Usage};
use serde::{Deserialize, Serialize};

/// Term with definition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Term {
    /// Term.
    pub term: String,
    /// Definition.
    pub definition: String,
}

/// Question with answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Qa {
    /// Question.
    pub question: String,
    /// Answer.
    pub answer: String,
}

/// Graded support exercise.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupportExercise {
    /// Question.
    pub question: String,
    /// Hint.
    pub hint: String,
    /// Answer.
    pub answer: String,
    /// Difficulty 1-3.
    pub level: u8,
}

/// Plan wynikowy: requirements per level (konieczne -> wykraczające).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Requirements {
    /// Konieczne (dopuszczający).
    pub konieczne: Vec<String>,
    /// Podstawowe (dostateczny).
    pub podstawowe: Vec<String>,
    /// Rozszerzające (dobry).
    pub rozszerzajace: Vec<String>,
    /// Dopełniające (bardzo dobry).
    pub dopelniajace: Vec<String>,
    /// Wykraczające (celujący).
    pub wykraczajace: Vec<String>,
}

/// Support part for students who struggle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Support {
    /// Simplified explanation.
    pub explanation: String,
    /// Worked example.
    pub worked_example: String,
    /// Diagnostic quiz.
    pub diagnostic: Vec<Qa>,
    /// Graded exercises.
    pub exercises: Vec<SupportExercise>,
    /// Catch-up plan.
    pub catch_up: String,
}

/// Materials of one unit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnitMaterials {
    /// Unit summary for students.
    pub summary: String,
    /// Key terms.
    pub key_terms: Vec<Term>,
    /// Practice exercises (answers go to the teacher's key).
    pub exercises: Vec<Qa>,
    /// Plan wynikowy requirements.
    pub requirements: Requirements,
    /// Support part.
    pub support: Support,
}

/// Materials task for one unit.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialsTask {
    /// Class facts.
    pub context: ClassContext,
    /// Teacher prompt (PII-scrubbed).
    pub prompt: String,
    /// Year outline.
    pub outline: Outline,
    /// Unit to cover.
    pub unit_index: u32,
    /// Lesson topics of the unit, in order.
    pub topics: Vec<String>,
}

/// Gateway response for a materials task.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialsResult {
    /// Materials.
    pub materials: UnitMaterials,
    /// Usage.
    pub usage: Usage,
}

//! Phase 16 (the pilot teacher, 2026-11-09): the teacher changes a lesson's topic and asks the AI to fit the
//! rest of the lesson (goals, course, requirements, culture references) to it. The suggestion is
//! returned to the open editor; nothing is saved until the teacher saves the lesson.

use crate::generation::{ClassContext, LessonDraft, Outline, Usage};
use serde::{Deserialize, Serialize};

/// Gateway task: one lesson for a new topic, in the context of its unit.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LessonSuggestTask {
    /// Class facts.
    pub context: ClassContext,
    /// Teacher's year-plan prompt (PII-scrubbed).
    pub prompt: String,
    /// Year outline.
    pub outline: Outline,
    /// Unit of the lesson.
    pub unit_index: u32,
    /// Lesson number in the year.
    pub seq: u32,
    /// The teacher's new topic (PII-scrubbed).
    pub topic: String,
    /// Topics of the other lessons of the unit, in order (continuity, no repetition).
    #[serde(default)]
    pub neighbours: Vec<String>,
}

/// The suggested lesson (its topic is always the teacher's).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LessonSuggestResult {
    /// Suggested lesson.
    pub lesson: LessonDraft,
    /// Token usage.
    pub usage: Usage,
}

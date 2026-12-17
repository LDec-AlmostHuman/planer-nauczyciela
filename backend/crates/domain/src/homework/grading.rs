//! Phase 23 Stage 2, step H5 (the user's decision 2026-12-11: "AI drafts, teacher decides"): the
//! assistant drafts the descriptive grade of one handed-in work - a word on the whole, points and a
//! short note per task - from the tasks, the key and the pupil's answers. No name and no register
//! number go out; the teacher edits the draft and only the teacher returns it to the pupil.

use super::task::{Checked, KeyItem, Task};
use crate::generation::Usage;
use crate::studio::GradeStep;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// One task as the assistant sees it: the task, the key, the pupil's answer, the automatic check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GradeItem {
    /// Task number.
    pub n: u16,
    /// example | open | choice | calc.
    pub kind: String,
    /// The task.
    pub text: String,
    /// Options of a choice.
    #[serde(default)]
    pub options: Vec<String>,
    /// Points for the task.
    pub points: u16,
    /// The key (the right option written out for a choice).
    pub key: String,
    /// The pupil's answer as text ("" when none).
    pub answer: String,
    /// The automatic check: right, wrong, or none (open tasks).
    pub right: Option<bool>,
}

/// Gateway task: the draft of one work's grade.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GradeTask {
    /// Subject, e.g. "Język polski".
    pub subject: String,
    /// School type and grade, e.g. "liceum ogólnokształcące, klasa 4".
    pub class: String,
    /// Title of the homework.
    pub title: String,
    /// What the pupils were told.
    #[serde(default)]
    pub intro: String,
    /// The tasks with the pupil's answers (examples left out).
    pub items: Vec<GradeItem>,
}

/// One task's points and note in a draft.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskGrade {
    /// Task number.
    pub n: u16,
    /// Points given.
    pub points: u16,
    /// A short note for the pupil ("" when none).
    #[serde(default)]
    pub note: String,
}

/// The draft: a word on the whole work, points and notes per task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GradeDraft {
    /// The descriptive grade for the pupil.
    pub feedback: String,
    /// Per task.
    pub tasks: Vec<TaskGrade>,
}

/// The gateway's answer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradeResult {
    /// The draft (points already within each task's range).
    pub draft: GradeDraft,
    /// Token usage.
    pub usage: Usage,
}

/// The pupil's answer as text: a choice as its letter and option ("b) Juliusz Słowacki").
pub fn answer_text(task: &Task, answer: Option<&Value>) -> String {
    match answer {
        Some(Value::Number(i)) => i
            .as_u64()
            .and_then(|i| {
                task.options
                    .get(i as usize)
                    .map(|o| format!("{}) {o}", letter(i as usize)))
            })
            .unwrap_or_default(),
        Some(Value::String(s)) => s.trim().to_string(),
        _ => String::new(),
    }
}

/// The key as text: a choice's right option written out.
pub fn key_text(task: &Task, key: Option<&KeyItem>) -> String {
    match key {
        Some(KeyItem {
            correct: Some(i), ..
        }) if task.kind == "choice" => task
            .options
            .get(*i)
            .map(|o| format!("{}) {o}", letter(*i)))
            .unwrap_or_default(),
        Some(k) => k.answer.trim().to_string(),
        None => String::new(),
    }
}

fn letter(i: usize) -> char {
    char::from(b'a' + (i.min(25) as u8))
}

/// The items for the assistant: every task but the examples, with the key, the answer, the check.
pub fn items(
    tasks: &[Task],
    key: &[KeyItem],
    answers: &Map<String, Value>,
    checked: &[Checked],
) -> Vec<GradeItem> {
    tasks
        .iter()
        .filter(|t| t.kind != "example")
        .map(|t| GradeItem {
            n: t.n,
            kind: t.kind.clone(),
            text: t.text.clone(),
            options: t.options.clone(),
            points: t.points,
            key: key_text(t, key.iter().find(|k| k.n == t.n)),
            answer: answer_text(t, answers.get(&t.n.to_string())),
            right: checked.iter().find(|c| c.n == t.n).and_then(|c| c.right),
        })
        .collect()
}

/// A draft fitted to the tasks: each task once, in order, points within its range; a task the
/// automatic check settled keeps the check's points (the assistant may still add a note); an
/// unanswered task gets 0.
pub fn fit(draft: GradeDraft, items: &[GradeItem], checked: &[Checked]) -> GradeDraft {
    let tasks = items
        .iter()
        .map(|i| {
            let given = draft.tasks.iter().find(|t| t.n == i.n);
            let auto = checked
                .iter()
                .find(|c| c.n == i.n)
                .filter(|c| c.right.is_some());
            let points = match (auto, given) {
                (Some(c), _) => c.points.min(i.points),
                _ if i.answer.is_empty() => 0,
                (None, Some(g)) => g.points.min(i.points),
                (None, None) => 0,
            };
            TaskGrade {
                n: i.n,
                points,
                note: given.map(|g| g.note.trim().to_string()).unwrap_or_default(),
            }
        })
        .collect();
    GradeDraft {
        feedback: draft.feedback.trim().to_string(),
        tasks,
    }
}

/// Points of a draft and the mark the scale gives for them (no scale: no mark).
pub fn total(draft: &GradeDraft, max: u32, scale: &[GradeStep]) -> (u32, Option<String>) {
    let got: u32 = draft.tasks.iter().map(|t| u32::from(t.points)).sum();
    (got, super::task::grade_for(scale, got, max))
}

#[cfg(test)]
#[path = "grading_tests.rs"]
mod tests;

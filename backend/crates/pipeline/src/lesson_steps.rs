//! A lesson's course as timed steps (2026-11-10, user: "It should be as list with timed steps").
//! The model answers with 3-7 steps of `minutes` and `what`; local grammars enforce the list, so
//! a small model can no longer answer with one phrase. The steps become the stored course, one
//! line per step ("10 min - ..."), the minutes adding up to the 45-minute lesson.

use domain::generation::LessonDraft;
use domain::plan::LessonRequirement;
use serde::Deserialize;
use serde_json::{Value, json};

/// Minutes of a lesson.
pub const LESSON_MIN: u32 = 45;

/// One step of the course.
#[derive(Debug, Clone, Deserialize)]
pub struct Step {
    /// Minutes.
    pub minutes: u32,
    /// What the teacher and the students do.
    pub what: String,
}

/// A lesson as the model writes it.
#[derive(Debug, Clone, Deserialize)]
pub struct RawLesson {
    topic: String,
    #[serde(default)]
    objectives: Vec<String>,
    #[serde(default)]
    steps: Vec<Step>,
    #[serde(default)]
    homework: Option<String>,
    #[serde(default)]
    reading: Option<String>,
    #[serde(default)]
    culture_refs: Vec<String>,
    #[serde(default)]
    requirements: Vec<LessonRequirement>,
    /// Phase 22 (C3): the lesson continues the topic before.
    #[serde(default)]
    continues: bool,
}

impl RawLesson {
    /// The stored lesson: the steps joined into the course.
    pub fn into_draft(self) -> LessonDraft {
        LessonDraft {
            topic: self.topic,
            objectives: self.objectives,
            activities: join(&self.steps),
            homework: self.homework,
            reading: self.reading,
            requirements: self.requirements,
            culture_refs: self.culture_refs,
            continues: self.continues,
        }
    }
}

/// Scale the minutes to the lesson length (whole minutes, each step at least 1).
pub fn fit_minutes(minutes: &[u32]) -> Vec<u32> {
    let sum: u32 = minutes.iter().sum();
    if minutes.is_empty() || sum == LESSON_MIN || sum == 0 {
        return minutes.to_vec();
    }
    let mut out: Vec<u32> = minutes
        .iter()
        .map(|m| ((f64::from(*m) * f64::from(LESSON_MIN) / f64::from(sum)).round() as u32).max(1))
        .collect();
    let total: i64 = out.iter().map(|m| i64::from(*m)).sum();
    // The rounding difference goes to the longest step.
    if let Some(i) = (0..out.len()).max_by_key(|i| out[*i]) {
        out[i] = (i64::from(out[i]) + i64::from(LESSON_MIN) - total).max(1) as u32;
    }
    out
}

/// The course text: one line per step.
pub fn join(steps: &[Step]) -> String {
    let steps: Vec<&Step> = steps.iter().filter(|s| !s.what.trim().is_empty()).collect();
    let minutes = fit_minutes(&steps.iter().map(|s| s.minutes).collect::<Vec<_>>());
    steps
        .iter()
        .zip(minutes)
        .map(|(s, m)| format!("{m} min - {}", s.what.trim()))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Schema of one lesson; `requirements` only when no podstawa is loaded (otherwise the
/// requirements are matched to the whole unit afterwards, `requirements_map`).
pub fn lesson_schema(with_requirements: bool) -> Value {
    let mut required = vec![
        "topic",
        "objectives",
        "steps",
        "homework",
        "reading",
        "culture_refs",
    ];
    let mut s = json!({
        "type": "object", "additionalProperties": false,
        "properties": {
            "topic": { "type": "string" },
            "objectives": { "type": "array", "items": { "type": "string" } },
            "steps": { "type": "array", "minItems": 3, "maxItems": 7, "items": {
                "type": "object", "additionalProperties": false, "required": ["minutes", "what"],
                "properties": { "minutes": { "type": "integer" }, "what": { "type": "string" } } } },
            "homework": { "type": ["string", "null"] },
            "reading": { "type": ["string", "null"] },
            "culture_refs": { "type": "array", "items": { "type": "string" } }
        }
    });
    if with_requirements {
        required.push("requirements");
        s["properties"]["requirements"] = json!({ "type": "array", "items": {
            "type": "object", "additionalProperties": false, "required": ["code", "text", "stage"],
            "properties": { "code": { "type": ["string", "null"] }, "text": { "type": "string" },
                "stage": { "type": "string", "enum": ["introduce", "practice", "check"] } } } });
    }
    s["required"] = json!(required);
    s
}

/// Schema of `{"lessons": [...]}`, exactly `n` lessons when given. Phase 22 (C3): each lesson
/// says first whether it continues the topic before (`continues`), then writes its topic.
pub fn lessons_schema(n: Option<u32>, with_requirements: bool) -> Value {
    let one = lesson_schema(with_requirements);
    let mut props = serde_json::Map::new();
    props.insert("continues".into(), json!({ "type": "boolean" }));
    if let Some(p) = one["properties"].as_object() {
        props.extend(p.clone());
    }
    let mut required = vec![json!("continues")];
    required.extend(one["required"].as_array().cloned().unwrap_or_default());
    let mut item = one;
    item["properties"] = Value::Object(props);
    item["required"] = Value::Array(required);
    let mut s = json!({
        "type": "object", "additionalProperties": false, "required": ["lessons"],
        "properties": { "lessons": { "type": "array", "items": item } }
    });
    if let Some(n) = n {
        s["properties"]["lessons"]["minItems"] = json!(n);
        s["properties"]["lessons"]["maxItems"] = json!(n);
    }
    s
}

/// Phase 22 (C3, the pilot teacher's rozkład: "Temat · 2 godz."): a topic may take several lessons.
pub const CONTINUES_RULE: &str = "Temat, który wymaga więcej czasu, możesz rozpisać na 2 kolejne lekcje (najwyżej 4): \
każda następna lekcja tego tematu ma continues = true, ten sam temat oraz własne cele i przebieg (np. pierwsza \
godzina - wprowadzenie, druga - ćwiczenia). Pozostałe lekcje, w tym pierwsza lekcja działu, mają continues = false. ";

/// What the prompt asks for the course.
pub const STEPS_RULE: &str = "Przebieg lekcji podaj w polu steps jako 3-7 kroków: minutes (liczba minut) i what \
(co robią nauczyciel i uczniowie - 1-2 konkretne zdania: zadanie, materiał, forma pracy). Kroki razem trwają 45 minut. ";

#[cfg(test)]
mod tests;

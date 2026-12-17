//! Materials task: student summary, terms, exercises, plan wynikowy and the support part for one unit.

use crate::{ATTEMPTS, PipelineError, prompts};
use domain::generation::{Unit, Usage};
use domain::materials::{MaterialsResult, MaterialsTask, UnitMaterials};
use llm::{Hint, Provider, Request, Tier};
use serde_json::{Map, Value, json};

/// What the materials of a dział are; the single prompt and the chat's pack ask for the same.
const ASK: &str = "- summary: zwięzłe podsumowanie dla ucznia (8-15 zdań), językiem zrozumiałym dla tej klasy;\n\
- key_terms: 5-10 kluczowych pojęć z krótkimi definicjami;\n\
- exercises: 4-8 zadań utrwalających z odpowiedziami (odpowiedzi trafią tylko do klucza nauczyciela);\n\
- requirements: plan wynikowy - wymagania konieczne (ocena dopuszczająca), podstawowe (dostateczna), \
rozszerzające (dobra), dopełniające (bardzo dobra) i wykraczające (celująca), po 2-5 punktów, \
sformułowane operacyjnie (\"Uczeń ...\");\n\
- support: materiał wyrównawczy dla uczniów mających trudności - proste wyjaśnienie, przykład \
rozwiązany krok po kroku, 3-6 pytań diagnostycznych z odpowiedziami, 4-8 zadań o rosnącej trudności \
(level 1-3) ze wskazówką i rozwiązaniem oraz plan nadrobienia zaległości.";

/// The class and the teacher's prompt.
fn head(task: &MaterialsTask) -> String {
    // Phase 25: a long podstawa shows the requirements nearest the dział's topics.
    let words = format!("{} {}", task.prompt, task.topics.join(" "));
    format!(
        "Klasa:\n{}\nPolecenie nauczyciela:\n\"\"\"\n{}\n\"\"\"\n\n",
        prompts::class_facts(&task.context, &words),
        task.prompt.trim()
    )
}

/// The dział and its lesson topics.
fn unit_text(task: &MaterialsTask, title: &str) -> String {
    let topics: Vec<String> = task
        .topics
        .iter()
        .enumerate()
        .map(|(i, t)| format!("{}. {t}", i + 1))
        .collect();
    format!(
        "Dział {} \"{}\" - tematy lekcji:\n{}",
        task.unit_index,
        title,
        topics.join("\n")
    )
}

fn user(task: &MaterialsTask, title: &str) -> String {
    format!(
        "{}{}\n\nPrzygotuj materiały do tego działu:\n{ASK}",
        head(task),
        unit_text(task, title)
    )
}

fn unit_of(task: &MaterialsTask) -> Result<&Unit, PipelineError> {
    task.outline
        .units
        .iter()
        .find(|u| u.index == task.unit_index)
        .ok_or_else(|| PipelineError::Invalid("unknown unit".into()))
}

/// 2026-12-11: the field of a dział's materials in the chat's answer for several działy (the
/// lessons' are `dzial_N` - both may wait at once, so they differ).
pub fn materials_key(index: u32) -> String {
    format!("materialy_{index}")
}

/// 2026-12-11 (the year plan in the teacher's own chat, Phase 22 B5): every waiting dział's
/// materials in one prompt, each in its own field (`materials_key`); `None` without tasks or for
/// a dział the outline does not have. Each field is then checked by `run_materials` as a model's
/// answer is.
pub fn pack_request(tasks: &[MaterialsTask]) -> Option<Request> {
    let first = tasks.first()?;
    let mut units = Vec::new();
    let mut props = Map::new();
    for t in tasks {
        let unit = unit_of(t).ok()?;
        units.push(unit_text(t, &unit.title));
        props.insert(materials_key(unit.index), schema());
    }
    let keys: Vec<Value> = props.keys().map(|k| Value::String(k.clone())).collect();
    let user = format!(
        "{}Przygotuj materiały do każdego z działów niżej - dla każdego działu w osobnym polu \
materialy_N, gdzie N to numer działu. W każdym polu:\n{ASK}\n\n{}",
        head(first),
        units.join("\n\n")
    );
    Some(Request {
        tier: Tier::Lessons,
        system: prompts::SYSTEM.into(),
        user,
        schema: json!({
            "type": "object", "additionalProperties": false, "required": keys, "properties": props
        }),
        max_tokens: (16_000 * tasks.len() as u32).min(64_000),
        hint: Hint::Materials {
            unit_title: unit_of(first).ok()?.title.clone(),
        },
    })
}

pub(crate) fn schema() -> Value {
    let strings = json!({ "type": "array", "items": { "type": "string" } });
    let qa = json!({ "type": "array", "items": { "type": "object", "additionalProperties": false,
        "required": ["question", "answer"], "properties": { "question": { "type": "string" }, "answer": { "type": "string" } } } });
    json!({
        "type": "object", "additionalProperties": false,
        "required": ["summary", "key_terms", "exercises", "requirements", "support"],
        "properties": {
            "summary": { "type": "string" },
            "key_terms": { "type": "array", "items": { "type": "object", "additionalProperties": false,
                "required": ["term", "definition"], "properties": { "term": { "type": "string" }, "definition": { "type": "string" } } } },
            "exercises": qa,
            "requirements": { "type": "object", "additionalProperties": false,
                "required": ["konieczne", "podstawowe", "rozszerzajace", "dopelniajace", "wykraczajace"],
                "properties": { "konieczne": strings, "podstawowe": strings, "rozszerzajace": strings,
                    "dopelniajace": strings, "wykraczajace": strings } },
            "support": { "type": "object", "additionalProperties": false,
                "required": ["explanation", "worked_example", "diagnostic", "exercises", "catch_up"],
                "properties": {
                    "explanation": { "type": "string" }, "worked_example": { "type": "string" },
                    "diagnostic": qa, "catch_up": { "type": "string" },
                    "exercises": { "type": "array", "items": { "type": "object", "additionalProperties": false,
                        "required": ["question", "hint", "answer", "level"],
                        "properties": { "question": { "type": "string" }, "hint": { "type": "string" },
                            "answer": { "type": "string" }, "level": { "type": "integer" } } } } } }
        }
    })
}

/// Clamp levels to 1-3 and drop empty items.
fn tidy(mut m: UnitMaterials) -> UnitMaterials {
    m.exercises.retain(|q| !q.question.trim().is_empty());
    m.key_terms.retain(|t| !t.term.trim().is_empty());
    m.support
        .diagnostic
        .retain(|q| !q.question.trim().is_empty());
    m.support
        .exercises
        .retain(|e| !e.question.trim().is_empty());
    for e in &mut m.support.exercises {
        e.level = e.level.clamp(1, 3);
    }
    m
}

/// Run the materials task.
pub async fn run_materials(
    p: &Provider,
    task: &MaterialsTask,
) -> Result<MaterialsResult, PipelineError> {
    let unit = unit_of(task)?;
    let req = Request {
        tier: Tier::Lessons,
        system: prompts::SYSTEM.into(),
        user: user(task, &unit.title),
        schema: schema(),
        max_tokens: 16_000,
        hint: Hint::Materials {
            unit_title: unit.title.clone(),
        },
    };
    let mut usage = Usage::default();
    let mut last = String::new();
    for attempt in 1..=ATTEMPTS {
        let c = p.complete(&req).await?;
        usage.input_tokens += c.input_tokens;
        usage.output_tokens += c.output_tokens;
        match serde_json::from_str::<UnitMaterials>(&c.text) {
            Ok(m) if !m.summary.trim().is_empty() => {
                return Ok(MaterialsResult {
                    materials: tidy(m),
                    usage,
                });
            }
            Ok(_) => last = "empty summary".into(),
            Err(e) => last = e.to_string(),
        }
        tracing::warn!(attempt, error = %last, "materials output rejected");
    }
    Err(PipelineError::Invalid(last))
}

#[cfg(test)]
#[path = "materials_tests.rs"]
mod tests;

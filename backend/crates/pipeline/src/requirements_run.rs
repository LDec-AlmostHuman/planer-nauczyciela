//! Phase 25 B6 (2026-12-12; the user: "Drop, offer the map" - "the class page offers 'Przypisz
//! wymagania z nowej podstawy' (the requirements map on the copied plan)"): the podstawa's
//! requirements matched to a dział's lessons as they are. A plan moved to the next school year
//! onto the new primary text keeps its lessons and the teacher's edits, but not their codes - the
//! same codes name other requirements there (`db::class_year::copy_work`). This gives the lessons
//! the new text's requirements without touching anything else.
//!
//! The model: the same two steps as after writing a dział (`requirements_map::run_map`), the
//! stages from the order (`requirements_map::tags`). The teacher's own chat: one request for the
//! dział - or for every waiting dział (`pack_request`, a field `wymagania_N` each) - with the
//! whole podstawa and the lessons, answering 0-3 codes per lesson; codes not on the class's list
//! are dropped and the stages again come from the order, so the chat and the model agree.

use crate::PipelineError;
use crate::lessons::rotated_codes;
use crate::prompts::{SYSTEM, class_facts_full};
use crate::requirements_map::{run_map, tags};
use domain::generation::{LessonDraft, LessonsResult, RequirementsTask, Unit, Usage};
use domain::plan::curriculum::OfficialRequirement;
use llm::{Hint, Provider, Request, Tier};
use serde::Deserialize;
use serde_json::{Map, Value, json};

/// Most requirements one lesson gets (the model's step 2 gives 0-3 too).
pub const PER_LESSON: usize = 3;

fn unit_of(task: &RequirementsTask) -> Result<&Unit, PipelineError> {
    task.outline
        .units
        .iter()
        .find(|u| u.index == task.unit_index)
        .ok_or_else(|| PipelineError::Invalid("unknown unit".into()))
}

/// The lessons with the requirements of `codes` (per lesson), stages from the order.
fn apply(lessons: &mut [LessonDraft], codes: &[Vec<String>], official: &[OfficialRequirement]) {
    let topics: Vec<String> = lessons.iter().map(|l| l.topic.clone()).collect();
    for (l, t) in lessons.iter_mut().zip(tags(&topics, codes, official)) {
        l.requirements = t;
    }
}

/// The model: the requirements map on the dział's lessons. Without a podstawa (or lessons) the
/// lessons come back as they are.
pub async fn run_requirements(
    p: &Provider,
    task: &RequirementsTask,
) -> Result<LessonsResult, PipelineError> {
    let unit = unit_of(task)?;
    let mut lessons = task.lessons.clone();
    if task.context.podstawa.is_empty() || lessons.is_empty() {
        return Ok(LessonsResult {
            lessons,
            usage: Usage::default(),
        });
    }
    let (codes, usage) = run_map(p, &task.context, unit, &lessons).await?;
    apply(&mut lessons, &codes, &task.context.podstawa);
    Ok(LessonsResult { lessons, usage })
}

/// The pack's field of a dział ("wymagania_3").
pub fn requirements_key(index: u32) -> String {
    format!("wymagania_{index}")
}

/// Schema of one dział's answer: exactly `n` lessons, each with at most `PER_LESSON` codes.
pub fn schema(n: usize) -> Value {
    json!({
        "type": "object", "additionalProperties": false, "required": ["lessons"],
        "properties": { "lessons": {
            "type": "array", "minItems": n, "maxItems": n,
            "items": {
                "type": "object", "additionalProperties": false, "required": ["requirements"],
                "properties": { "requirements": {
                    "type": "array", "maxItems": PER_LESSON, "items": { "type": "string" } } }
            }
        } }
    })
}

/// What the chat does (the facts and the podstawa come first).
const RULE: &str = "Lekcje poniżej są już ułożone przez nauczyciela - nie zmieniaj ich. Klasa realizuje podaną \
podstawę programową, a lekcje nie mają jeszcze przypisanych jej wymagań. Do każdej lekcji podaj 0-3 kody wymagań \
tej podstawy, nad którymi lekcja rzeczywiście pracuje - dopasuj je po treści lekcji i jej celach, nie po kolejności \
listy. Lekcja organizacyjna, lekcja bez nowych treści albo dział spoza podstawy może zostać bez wymagań (pusta \
tablica). Lekcja sprawdzająca (sprawdzian, test) podaje wymagania, które sprawdza.";

/// The codes rule, with an example from the class's own list.
fn codes_rule(official: &[OfficialRequirement]) -> String {
    let example = official.first().map_or("I.1.2", |r| r.code.as_str());
    format!(
        "Podawaj same kody wymagań, dokładnie w postaci z listy (np. {example}); nie używaj kodów spoza listy \
ani starszych podstaw."
    )
}

/// One dział: its title, goals and lessons (topic and goals each).
fn unit_text(unit: &Unit, lessons: &[LessonDraft]) -> String {
    let list: Vec<String> = lessons
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let goals = if l.objectives.is_empty() {
                String::new()
            } else {
                format!(" - cele: {}", l.objectives.join("; "))
            };
            format!("{}. {}{goals}", i + 1, l.topic)
        })
        .collect();
    format!(
        "Dział {}. {}\nCele działu: {}\nLekcje ({}):\n{}\n",
        unit.index,
        unit.title,
        unit.goals.join("; "),
        lessons.len(),
        list.join("\n")
    )
}

fn request(first: &RequirementsTask, body: String, schema: Value, lessons: usize) -> Request {
    let c = &first.context;
    let unit = unit_of(first).ok();
    Request {
        tier: Tier::Lessons,
        system: SYSTEM.into(),
        user: format!(
            "Klasa:\n{}\n\n{RULE} {}\n\n{}",
            class_facts_full(c),
            codes_rule(&c.podstawa),
            body.trim_end()
        ),
        schema,
        max_tokens: (60 * lessons as u32).clamp(1_000, 16_000),
        hint: Hint::Lessons {
            count: first.lessons.len() as u32,
            unit_title: unit.map(|u| u.title.clone()).unwrap_or_default(),
            codes: rotated_codes(c, unit.map_or(1, |u| u.from_seq)),
            first: 1,
        },
    }
}

/// The prompt of one dział.
pub fn chat_request(task: &RequirementsTask) -> Result<Request, PipelineError> {
    let unit = unit_of(task)?;
    let n = task.lessons.len();
    let body = format!(
        "{}\nOdpowiedz jednym obiektem JSON: tablica lessons ma dokładnie {n} pozycji, w kolejności lekcji, każda \
z tablicą requirements (kody).",
        unit_text(unit, &task.lessons)
    );
    Ok(request(task, body, schema(n), n))
}

/// Every waiting dział in one prompt (a field `wymagania_N` per dział); `None` without tasks.
pub fn pack_request(tasks: &[RequirementsTask]) -> Option<Request> {
    let first = tasks.first()?;
    let mut props = Map::new();
    let mut body = String::from(
        "Dopasuj wymagania do lekcji kilku działów. Odpowiedz jednym obiektem JSON, w którym każdy dział jest polem \
wymagania_N (N - numer działu) z tablicą lessons: dokładnie tyle pozycji, ile lekcji ma dział, w kolejności lekcji, \
każda z tablicą requirements (kody).\n",
    );
    let mut total = 0;
    for t in tasks {
        let unit = unit_of(t).ok()?;
        let key = requirements_key(unit.index);
        body.push_str(&format!("\n### {key}\n{}", unit_text(unit, &t.lessons)));
        props.insert(key, schema(t.lessons.len()));
        total += t.lessons.len();
    }
    let keys: Vec<Value> = props.keys().map(|k| Value::String(k.clone())).collect();
    let schema = json!({
        "type": "object", "additionalProperties": false, "required": keys, "properties": props
    });
    Some(request(first, body, schema, total))
}

/// A code as a chat may give it: the code, or a tag object with one.
#[derive(Deserialize)]
#[serde(untagged)]
enum RawCode {
    Code(String),
    Tag { code: Option<String> },
}

#[derive(Deserialize)]
struct RawLesson {
    #[serde(default)]
    requirements: Vec<RawCode>,
}

#[derive(Deserialize)]
struct RawLessons {
    lessons: Vec<RawLesson>,
}

/// The codes of the class's list, each once, at most `PER_LESSON`.
fn known(raw: RawLesson, official: &[OfficialRequirement]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for r in raw.requirements {
        let code = match r {
            RawCode::Code(c) => Some(c),
            RawCode::Tag { code } => code,
        };
        let Some(code) = code.map(|c| c.trim().to_string()) else {
            continue;
        };
        if official.iter().any(|o| o.code == code) && !out.contains(&code) {
            out.push(code);
        }
    }
    out.truncate(PER_LESSON);
    out
}

/// The requirements of one dział from the chat: the prompt (`Provider::Capture`) or the pasted
/// answer (`Provider::Pasted`) - refused, with the reason for the chat, when it has another
/// number of lessons than the dział.
pub async fn run_requirements_chat(
    p: &Provider,
    task: &RequirementsTask,
) -> Result<LessonsResult, PipelineError> {
    let unit = unit_of(task)?;
    let n = task.lessons.len();
    let c = p.complete(&chat_request(task)?).await?;
    let raw: RawLessons = serde_json::from_str(&c.text)
        .map_err(|e| PipelineError::Invalid(format!("the JSON does not match the schema: {e}")))?;
    if raw.lessons.len() != n {
        return Err(PipelineError::Invalid(format!(
            "dział {} ma {n} lekcji, a odpowiedź ma {} - podaj dokładnie {n} pozycji w tablicy lessons",
            unit.index,
            raw.lessons.len()
        )));
    }
    let official = &task.context.podstawa;
    let codes: Vec<Vec<String>> = raw
        .lessons
        .into_iter()
        .map(|l| known(l, official))
        .collect();
    let mut lessons = task.lessons.clone();
    apply(&mut lessons, &codes, official);
    Ok(LessonsResult {
        lessons,
        usage: Usage {
            input_tokens: c.input_tokens,
            output_tokens: c.output_tokens,
        },
    })
}

#[cfg(test)]
#[path = "requirements_run_tests.rs"]
mod tests;

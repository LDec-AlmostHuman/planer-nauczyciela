//! Phase 22 (B5, the pilot teacher's prototype: the rozkład in the teacher's own ChatGPT or Claude chat): the
//! lessons of a dział by the chat. `lessons_run` writes a dział in parts of a few lessons and then
//! matches the podstawa's requirements in several more requests - built for Bielik's 8k context,
//! while a prompt to copy holds one request. A chat model takes a whole dział, so one request
//! asks for all its lessons with the requirement codes inline (`prompts_chat`); the answer goes
//! through the same parsing, fixed topics, hours and checks as the model's. `pack_request` puts
//! every waiting dział in one prompt, each in its own field (`dzial_N`).

use crate::PipelineError;
use crate::lesson_steps::{RawLesson, lessons_schema};
use crate::lessons::{blocks, finish, fit, fixed_topics, keep_topics, rotated_codes};
use crate::lessons_parts::Part;
use crate::prompts::SYSTEM;
use crate::prompts_chat::{UnitAsk, lessons_chat_user, unit_key};
use domain::generation::{LessonsResult, LessonsTask, Unit, Usage};
use llm::{Hint, Provider, Request, Tier};
use serde::Deserialize;
use serde_json::{Map, Value};

#[derive(Deserialize)]
struct RawLessons {
    lessons: Vec<RawLesson>,
}

fn unit_of(task: &LessonsTask) -> Result<&Unit, PipelineError> {
    task.outline
        .units
        .iter()
        .find(|u| u.index == task.unit_index)
        .ok_or_else(|| PipelineError::Invalid("unknown unit".into()))
}

/// Lessons of the dział: its own count, or the teacher's fixed topics (an imported rozkład).
fn count(task: &LessonsTask, unit: &Unit) -> u32 {
    if task.topics.is_empty() {
        unit.lessons
    } else {
        task.topics.len() as u32
    }
}

fn ask<'a>(task: &LessonsTask, unit: &'a Unit) -> UnitAsk<'a> {
    let n = count(task, unit);
    UnitAsk {
        unit,
        part: Part {
            first: 1,
            count: n,
            earlier: Vec::new(),
        },
        fixed: fixed_topics(&task.topics, &task.conts),
    }
}

fn request(task: &LessonsTask, asks: &[UnitAsk], schema: Value) -> Request {
    let first = &asks[0];
    let total: u32 = asks.iter().map(|a| a.part.count).sum();
    Request {
        tier: Tier::Lessons,
        system: SYSTEM.into(),
        user: lessons_chat_user(&task.context, &task.prompt, &task.outline, asks),
        schema,
        max_tokens: (1_500 * total).clamp(4_000, 64_000),
        hint: Hint::Lessons {
            count: first.part.count,
            unit_title: first.unit.title.clone(),
            codes: rotated_codes(&task.context, first.unit.from_seq),
            first: 1,
        },
    }
}

/// The prompt of one dział: all its lessons, requirements inline.
pub fn chat_request(task: &LessonsTask) -> Result<Request, PipelineError> {
    let unit = unit_of(task)?;
    let a = ask(task, unit);
    let schema = lessons_schema(Some(a.part.count), true);
    Ok(request(task, &[a], schema))
}

/// Every waiting dział in one prompt (the answer has a field `dzial_N` per dział); `None`
/// without tasks.
pub fn pack_request(tasks: &[LessonsTask]) -> Option<Request> {
    let first = tasks.first()?;
    let mut asks = Vec::new();
    let mut props = Map::new();
    for t in tasks {
        let unit = unit_of(t).ok()?;
        let a = ask(t, unit);
        props.insert(
            unit_key(unit.index),
            lessons_schema(Some(a.part.count), true),
        );
        asks.push(a);
    }
    let keys: Vec<Value> = props.keys().map(|k| Value::String(k.clone())).collect();
    let schema = serde_json::json!({
        "type": "object", "additionalProperties": false, "required": keys, "properties": props
    });
    Some(request(first, &asks, schema))
}

/// The lessons of one dział from the chat: the prompt (`Provider::Capture`) or the pasted answer
/// (`Provider::Pasted`), checked like the model's - and refused, with the reason for the chat, when
/// it has another number of lessons than the dział.
pub async fn run_lessons_chat(
    p: &Provider,
    task: &LessonsTask,
) -> Result<LessonsResult, PipelineError> {
    let unit = unit_of(task)?;
    let n = count(task, unit) as usize;
    let c = p.complete(&chat_request(task)?).await?;
    let raw: RawLessons = serde_json::from_str(&c.text)
        .map_err(|e| PipelineError::Invalid(format!("the JSON does not match the schema: {e}")))?;
    if raw.lessons.len() != n {
        return Err(PipelineError::Invalid(format!(
            "dział {} ma {n} lekcji, a odpowiedź ma {} - podaj dokładnie {n} lekcji w tablicy lessons",
            unit.index,
            raw.lessons.len()
        )));
    }
    let list = raw.lessons.into_iter().map(RawLesson::into_draft).collect();
    let mut all = keep_topics(
        fit(list, n, &unit.title, &task.context.podstawa_readings),
        &task.topics,
    );
    // Phase 22 (C3): the teacher's hours win over the chat's.
    if !task.topics.is_empty() {
        for (i, l) in all.iter_mut().enumerate() {
            l.continues = task.conts.get(i).copied().unwrap_or(false);
        }
    }
    blocks(&mut all);
    Ok(LessonsResult {
        lessons: finish(all, &task.context),
        usage: Usage {
            input_tokens: c.input_tokens,
            output_tokens: c.output_tokens,
        },
    })
}

#[cfg(test)]
#[path = "lessons_chat_tests.rs"]
mod tests;

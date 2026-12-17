//! Lessons task: exactly `unit.lessons` lessons (or the teacher's fixed topics), written in parts
//! of at most `PART_MAX` lessons. 2026-11-10 (kit rehearsal, user: "quality is more important"):
//! Bielik 11B with the Mac's 8k context returned 1, then 12 of 13 lessons in one answer - a part
//! of a few lessons fits the context with room to spare and comes back complete. Each part sees
//! the whole unit and the lessons already written, so the unit stays one coherent whole.

use crate::lesson_steps::RawLesson;
use crate::lessons::{blocks, finish, fit, fixed_topics, keep_topics, rotated_codes};
pub use crate::lessons_parts::{PART_MAX, Part, ends_unit, parts, task_line};
use crate::requirements_map::{run_map, tags};
use crate::{ATTEMPTS, PipelineError, prompts};
use domain::generation::{LessonDraft, LessonsResult, LessonsTask, Unit, Usage};
use llm::{Hint, Provider, Request, Tier};
use serde::Deserialize;

#[derive(Deserialize)]
struct RawLessons {
    lessons: Vec<RawLesson>,
}

/// Run the lessons task for one unit, part by part.
pub async fn run_lessons(p: &Provider, task: &LessonsTask) -> Result<LessonsResult, PipelineError> {
    let unit = task
        .outline
        .units
        .iter()
        .find(|u| u.index == task.unit_index)
        .ok_or_else(|| PipelineError::Invalid("unknown unit".into()))?;
    // Phase 17: an imported rozkład fixes the topics; the AI fills goals and course only.
    let n = if task.topics.is_empty() {
        unit.lessons
    } else {
        task.topics.len() as u32
    };
    let mut usage = Usage::default();
    let mut all: Vec<LessonDraft> = Vec::new();
    llm::progress::set_total(n);
    for (first, count) in parts(n, PART_MAX) {
        let part = Part {
            first,
            count,
            earlier: all.iter().map(|l| l.topic.clone()).collect(),
        };
        let from = first as usize - 1;
        let topics: Vec<String> = task
            .topics
            .iter()
            .skip(from)
            .take(count as usize)
            .cloned()
            .collect();
        let conts: Vec<bool> = task
            .conts
            .iter()
            .skip(from)
            .take(count as usize)
            .copied()
            .collect();
        let (mut list, u) = run_part(p, task, unit, &part, &topics, &conts).await?;
        usage.input_tokens += u.input_tokens;
        usage.output_tokens += u.output_tokens;
        list = keep_topics(list, &topics);
        all.extend(list);
        llm::progress::set_done(all.len() as u32);
    }
    // Phase 22 (C3): topics of several hours - the teacher's hours win over the model's.
    if !task.topics.is_empty() {
        for (i, l) in all.iter_mut().enumerate() {
            l.continues = task.conts.get(i).copied().unwrap_or(false);
        }
    }
    blocks(&mut all);
    // The podstawa's requirements matched to the whole unit by meaning (`requirements_map`).
    if !task.context.podstawa.is_empty() {
        let (codes, u) = run_map(p, &task.context, unit, &all).await?;
        usage.input_tokens += u.input_tokens;
        usage.output_tokens += u.output_tokens;
        let topics: Vec<String> = all.iter().map(|l| l.topic.clone()).collect();
        for (l, t) in all
            .iter_mut()
            .zip(tags(&topics, &codes, &task.context.podstawa))
        {
            l.requirements = t;
        }
    }
    Ok(LessonsResult {
        lessons: finish(all, &task.context),
        usage,
    })
}

/// One part: retries, then deterministic pad/truncate to `part.count`.
async fn run_part(
    p: &Provider,
    task: &LessonsTask,
    unit: &Unit,
    part: &Part,
    topics: &[String],
    conts: &[bool],
) -> Result<(Vec<LessonDraft>, Usage), PipelineError> {
    let n = part.count as usize;
    let req = Request {
        tier: Tier::Lessons,
        system: prompts::SYSTEM.into(),
        user: format!(
            "{}{}",
            prompts::lessons_user(&task.context, &task.prompt, &task.outline, unit, part),
            fixed_topics(topics, conts)
        ),
        schema: crate::schemas::lessons_part(part.count, task.context.podstawa.is_empty()),
        max_tokens: (1_500 * part.count).clamp(4_000, 32_000),
        hint: Hint::Lessons {
            count: part.count,
            unit_title: unit.title.clone(),
            codes: rotated_codes(&task.context, unit.from_seq + part.first - 1),
            first: part.first,
        },
    };
    let mut usage = Usage::default();
    let mut best: Vec<LessonDraft> = Vec::new();
    // Progress: the lessons are the objects of the answer's "lessons" array (JSON depth 2).
    llm::progress::set_request(part.count, 2);
    for attempt in 1..=ATTEMPTS {
        let c = p.complete(&req).await?;
        usage.input_tokens += c.input_tokens;
        usage.output_tokens += c.output_tokens;
        // The timed steps become the course text (`lesson_steps`).
        let parsed = serde_json::from_str::<RawLessons>(&c.text).map(|r| {
            r.lessons
                .into_iter()
                .map(RawLesson::into_draft)
                .collect::<Vec<_>>()
        });
        match parsed {
            Ok(list) if list.len() == n => {
                return Ok((
                    fit(list, n, &unit.title, &task.context.podstawa_readings),
                    usage,
                ));
            }
            Ok(list) => {
                tracing::warn!(
                    attempt,
                    got = list.len(),
                    want = n,
                    part = part.first,
                    "lesson count mismatch"
                );
                if list.len().abs_diff(n) < best.len().abs_diff(n) || best.is_empty() {
                    best = list;
                }
            }
            Err(e) => tracing::warn!(attempt, error = %e, "lessons output rejected"),
        }
    }
    if best.is_empty() {
        return Err(PipelineError::Invalid("no usable lessons".into()));
    }
    Ok((
        fit(best, n, &unit.title, &task.context.podstawa_readings),
        usage,
    ))
}

#[cfg(test)]
mod tests;

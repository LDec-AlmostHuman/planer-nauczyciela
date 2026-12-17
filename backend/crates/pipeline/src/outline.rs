//! Outline task: ask the model, then force the lesson counts to the real slot total and assign
//! consecutive slot and period ranges. The LLM never decides how many lessons exist.

use crate::{ATTEMPTS, PipelineError, prompts};
pub use domain::generation::assign_ranges;
use domain::generation::{
    ClassContext, Milestone, Outline, OutlineResult, OutlineTask, Unit, Usage,
};
use llm::{Hint, Provider, Request, Tier};
use serde::Deserialize;

#[derive(Deserialize)]
struct RawUnit {
    title: String,
    lessons: i64,
    #[serde(default)]
    goals: Vec<String>,
    #[serde(default)]
    milestone: Option<Milestone>,
}

#[derive(Deserialize)]
struct RawOutline {
    #[serde(default)]
    summary: String,
    units: Vec<RawUnit>,
}

// `rescale` moved to `domain::plan::scale` (Phase 10: the portal rescales the outline when the
// reserve changes, and the portal must not depend on the pipeline crate).
pub use domain::plan::scale::rescale;

fn build(raw: RawOutline, ctx: &ClassContext) -> Result<Outline, PipelineError> {
    let raw_units: Vec<RawUnit> = raw
        .units
        .into_iter()
        .filter(|u| !u.title.trim().is_empty())
        .collect();
    if raw_units.is_empty() {
        return Err(PipelineError::Invalid("no units".into()));
    }
    let counts: Vec<u32> = raw_units
        .iter()
        .map(|u| u.lessons.clamp(1, 10_000) as u32)
        .collect();
    let scaled = rescale(&counts, ctx.total());
    let mut units: Vec<Unit> = raw_units
        .into_iter()
        .zip(scaled)
        .map(|(r, lessons)| Unit {
            index: 0,
            title: r.title.trim().to_string(),
            lessons,
            goals: r.goals,
            milestone: r.milestone,
            from_seq: 0,
            to_seq: 0,
            from_period: 0,
            to_period: 0,
        })
        .collect();
    assign_ranges(&mut units, ctx);
    Ok(Outline {
        summary: raw.summary,
        units,
    })
}

/// Run the outline task.
pub async fn run_outline(p: &Provider, task: &OutlineTask) -> Result<OutlineResult, PipelineError> {
    let req = Request {
        tier: Tier::Outline,
        system: prompts::SYSTEM.into(),
        user: prompts::outline_user(&task.context, &task.prompt),
        schema: crate::schemas::outline(),
        max_tokens: 16_000,
        hint: Hint::Outline {
            total: task.context.total(),
        },
    };
    let mut usage = Usage::default();
    let mut last = String::new();
    for attempt in 1..=ATTEMPTS {
        let c = p.complete(&req).await?;
        usage.input_tokens += c.input_tokens;
        usage.output_tokens += c.output_tokens;
        match serde_json::from_str::<RawOutline>(&c.text)
            .map_err(|e| PipelineError::Invalid(e.to_string()))
        {
            Ok(raw) => match build(raw, &task.context) {
                Ok(outline) => return Ok(OutlineResult { outline, usage }),
                Err(e) => last = e.to_string(),
            },
            Err(e) => last = e.to_string(),
        }
        tracing::warn!(attempt, error = %last, "outline output rejected");
    }
    Err(PipelineError::Invalid(last))
}

#[cfg(test)]
#[path = "outline_tests.rs"]
pub(crate) mod tests;

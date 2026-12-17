//! Review task: the model checks the whole pack before it is shared (answers, calculations,
//! consistency of data, timing, coverage) and lists issues with suggestions.

use super::{prompts, prompts_item, schemas};
use crate::{ATTEMPTS, PipelineError};
use domain::generation::Usage;
use domain::studio::{ReviewIssue, ReviewResult, ReviewTask};
use llm::{Hint, Provider, Request, Tier};

fn user(task: &ReviewTask) -> String {
    let mut s = format!(
        "{}\nPropozycja lekcji (JSON):\n{}\n",
        prompts::brief(&task.context, &task.input, &[]),
        serde_json::to_string(&task.proposal).unwrap_or_default()
    );
    for m in &task.materials {
        s.push_str(&format!(
            "\nMateriał {} (JSON):\n{}\n",
            m.kind,
            serde_json::to_string(&m.content).unwrap_or_default()
        ));
    }
    s.push('\n');
    s.push_str(prompts_item::REVIEW);
    s
}

#[derive(serde::Deserialize)]
struct Raw {
    issues: Vec<ReviewIssue>,
}

/// Run the review.
pub async fn run_review(p: &Provider, task: &ReviewTask) -> Result<ReviewResult, PipelineError> {
    let req = Request {
        tier: Tier::Outline,
        system: prompts::SYSTEM.into(),
        user: user(task),
        schema: schemas::review(),
        max_tokens: 4_000,
        hint: Hint::StudioReview,
    };
    let mut usage = Usage::default();
    let mut last = String::new();
    for attempt in 1..=ATTEMPTS {
        let c = p.complete(&req).await?;
        usage.input_tokens += c.input_tokens;
        usage.output_tokens += c.output_tokens;
        match serde_json::from_str::<Raw>(&c.text) {
            Ok(r) => {
                let issues = r
                    .issues
                    .into_iter()
                    .filter(|i| {
                        matches!(i.severity.as_str(), "error" | "warning" | "suggestion")
                            && !i.message.trim().is_empty()
                    })
                    .collect();
                return Ok(ReviewResult { issues, usage });
            }
            Err(e) => last = e.to_string(),
        }
        tracing::warn!(attempt, error = %last, "studio review rejected");
    }
    Err(PipelineError::Invalid(last))
}

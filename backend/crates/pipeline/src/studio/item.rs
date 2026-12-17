//! Item task: regenerate one item of a material (Phase 09). The new item is checked in place -
//! the whole material must still have a valid shape.

use super::{prompts, prompts_item, schemas};
use crate::{ATTEMPTS, PipelineError};
use domain::generation::Usage;
use domain::studio::{ItemResult, ItemTask, validate_item};
use llm::{Hint, Provider, Request, Tier};
use serde_json::Value;

fn user(task: &ItemTask) -> String {
    format!(
        "{}{}\nZatwierdzona propozycja lekcji (JSON):\n{}{}\n\n{}",
        prompts::brief(&task.context, &task.input, &task.sources),
        prompts::culture_rule(prompts::culture_wanted(
            &task.input,
            Some(&task.proposal),
            &task.instruction,
        )),
        serde_json::to_string(&task.proposal).unwrap_or_default(),
        // Phase 21: a new item keeps the material's wzór.
        domain::studio::styles::prompt(&task.kind, task.input.settings.styles.get(&task.kind)),
        prompts_item::item(
            &task.kind,
            &task.path,
            &task.instruction,
            task.split,
            &serde_json::to_string(&task.material).unwrap_or_default()
        )
    )
}

/// Run the item task.
pub async fn run_item(p: &Provider, task: &ItemTask) -> Result<ItemResult, PipelineError> {
    if task.material.pointer(&task.path).is_none() {
        return Err(PipelineError::Invalid(format!("no item at {}", task.path)));
    }
    let req = Request {
        tier: Tier::Lessons,
        system: prompts::SYSTEM.into(),
        user: user(task),
        schema: if task.split {
            schemas::item_split(&task.kind)
        } else {
            schemas::item(&task.kind)
        },
        max_tokens: if task.split { 5_000 } else { 3_000 },
        hint: Hint::StudioItem {
            kind: task.kind.clone(),
            split: task.split,
        },
    };
    let mut usage = Usage::default();
    let mut last = String::new();
    for attempt in 1..=ATTEMPTS {
        let c = p.complete(&req).await?;
        usage.input_tokens += c.input_tokens;
        usage.output_tokens += c.output_tokens;
        match read(task, &c.text) {
            Ok((item, second)) => {
                return Ok(ItemResult {
                    item,
                    second,
                    usage,
                });
            }
            Err(e) => last = e,
        }
        tracing::warn!(attempt, kind = %task.kind, error = %last, "studio item rejected");
    }
    if last == super::material::UNCHANGED {
        return Err(PipelineError::Unchanged);
    }
    Err(PipelineError::Invalid(last))
}

/// The new item (and the second one of a split), checked in the material's place.
fn read(task: &ItemTask, text: &str) -> Result<(Value, Option<Value>), String> {
    let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let mut v = super::codes::cleaned(v);
    super::leaked::names(&mut v);
    super::leaked::apart(&mut v);
    super::leaked::cut(&mut v);
    let mut item = v.get("item").cloned().ok_or("missing item")?;
    if matches!(task.kind.as_str(), "quiz" | "test") {
        domain::studio::choice::settle(&mut item);
    }
    validate_item(&task.kind, &task.material, &task.path, &item)?;
    // Phase 27: an instruction that changed nothing is asked for again.
    let same = task.material.pointer(&task.path) == Some(&item);
    if !task.instruction.trim().is_empty() && same {
        return Err(super::material::UNCHANGED.into());
    }
    if !task.split {
        return Ok((item, None));
    }
    let second = v.get("second").cloned().ok_or("missing second item")?;
    validate_item(&task.kind, &task.material, &task.path, &second)?;
    if second == item {
        return Err("oba elementy są takie same".into());
    }
    Ok((item, Some(second)))
}

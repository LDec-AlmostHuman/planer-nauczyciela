//! Phase 21 (the user: "loop of questions before the first prompt"): the questions job. With no
//! questions (the request says enough) the proposal is queued at once; otherwise the questions
//! are kept in the design, which waits for the teacher's answers (`routes::studio::answers`).

use super::chat::ask;
use super::stages::Failure;
use super::studio::JobCtx;
use crate::state::AppState;
use domain::generation::Usage;
use domain::studio::{Clarification, QuestionsResult, QuestionsTask};
use serde_json::{Value, json};
use uuid::Uuid;

/// Ask the questions, then wait for the teacher or go on to the proposal.
pub async fn questions(state: &AppState, c: JobCtx) -> Result<Usage, Failure> {
    let task = QuestionsTask {
        context: c.context,
        input: c.input,
        sources: c.sources,
    };
    let r: QuestionsResult = ask(
        state,
        &c.code,
        &c.chat,
        &c.job_id,
        "/v1/tasks/studio-questions",
        &task,
    )
    .await?;
    let mut tx = db::system_tx(&state.db).await?;
    if r.questions.is_empty() {
        let variants = c.instruction.get("variants").and_then(Value::as_u64);
        queue_proposal(&mut tx, c.design.school_id, c.design.id, variants).await?;
    } else {
        // The stored request, not the scrubbed copy sent to the gateway.
        let mut input = c.design.input.clone();
        input.clarifications = r
            .questions
            .into_iter()
            .map(|question| Clarification {
                question,
                answer: String::new(),
            })
            .collect();
        db::studio::designs::set_input(&mut tx, c.design.id, &input).await?;
        db::studio::designs::set_status(&mut tx, c.design.id, "questions").await?;
    }
    tx.commit().await?;
    Ok(r.usage)
}

/// Queue the first proposal round (3 alternatives for "options", as when no questions are asked).
pub async fn queue_proposal(
    tx: &mut db::PgConnection,
    school_id: Uuid,
    design_id: Uuid,
    variants: Option<u64>,
) -> Result<(), db::DbError> {
    let variants = variants.unwrap_or(1).clamp(1, 3);
    db::studio::jobs::enqueue(
        tx,
        school_id,
        design_id,
        "proposal",
        None,
        Some(&json!({ "variants": variants })),
    )
    .await?;
    Ok(())
}

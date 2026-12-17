//! Phase 22 (the pilot teacher's prototype: "Kopiuj polecenie → Otwórz ChatGPT → Wklej wynik"): a studio job
//! answered by the teacher's own ChatGPT or Claude chat instead of a model. Without an answer the
//! job stops with the task the gateway would get (the worker parks it, status `paste`); with the
//! pasted answer it asks the gateway's `/v1/paste/...`, which runs the task's own pipeline on it -
//! so a chat's answer is parsed, normalised and checked exactly like a model's, and everything
//! after the call (storing, refs, locked items, drafts) is the same code. Phase 22 (B5): the year
//! plan's outline and lessons jobs too (`stages.rs`).

use super::client::{Caller, Refusal, call_job, send};
use super::failure::Failure;
use crate::state::AppState;
use db::studio::designs::Design;
use db::studio::jobs::StudioJob;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::json;

/// How a studio job gets its answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatMode {
    /// From the AI assistant (a model).
    Off,
    /// From the teacher's chat, not pasted yet: the job stops with its task.
    Ask,
    /// From the teacher's chat: the pasted answer.
    Answer(String),
}

impl ChatMode {
    /// The mode of this run: the lesson's choice or the teacher's assistant, and the answer.
    pub fn of(job: &StudioJob, design: &Design, caller: &Caller) -> Self {
        Self::from(job.pasted.as_deref(), design.via_chat, caller)
    }

    /// Phase 22 (B5): any job - its pasted answer, else the lesson's or plan's own choice of the
    /// chat, or the teacher's assistant set to the chat.
    pub fn from(pasted: Option<&str>, via_chat: bool, caller: &Caller) -> Self {
        match pasted {
            Some(text) => ChatMode::Answer(text.to_string()),
            None if via_chat || caller.chat() => ChatMode::Ask,
            None => ChatMode::Off,
        }
    }
}

/// The task a job waits with: the gateway path and the (scrubbed) task.
#[derive(Debug)]
pub struct Parked {
    /// `/v1/tasks/...`.
    pub path: String,
    /// The task as sent to the gateway.
    pub task: serde_json::Value,
}

/// The task's result: from the model, from the chat's pasted answer, or - no answer yet - the job
/// stops with the task for the teacher's chat.
pub async fn ask<T: Serialize, R: DeserializeOwned>(
    state: &AppState,
    caller: &Caller,
    mode: &ChatMode,
    job_id: &str,
    path: &str,
    task: &T,
) -> Result<R, Failure> {
    match mode {
        ChatMode::Off => call_job(state, path, caller, Some(job_id), task)
            .await
            .map_err(Failure::Gateway),
        ChatMode::Ask => Err(Failure::Paste(Box::new(Parked {
            path: path.to_string(),
            task: serde_json::to_value(task).map_err(|_| Failure::Db)?,
        }))),
        ChatMode::Answer(text) => {
            let paste = path.replacen("/v1/tasks/", "/v1/paste/", 1);
            let body = json!({ "task": task, "answer": text });
            // The licence only: no key travels for a pasted answer.
            let licence = Caller::licence(caller.code.clone());
            match send(state, &paste, &licence, Some(job_id), &body).await {
                Ok(r) => Ok(r),
                Err(Refusal::Answer(422, b)) if b["error"] == "paste_invalid" => Err(
                    Failure::PasteInvalid(b["detail"].as_str().unwrap_or_default().to_string()),
                ),
                Err(r) => Err(Failure::Gateway(r.error())),
            }
        }
    }
}

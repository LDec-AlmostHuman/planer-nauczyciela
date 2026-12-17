//! Phase 22 (the pilot teacher's prototype: "Alternatywnie: przygotuj pakiet w ChatGPT - Kopiuj polecenie →
//! Otwórz ChatGPT → Wklej pełny pakiet JSON → Wczytaj pakiet"): a lesson prepared in the teacher's
//! own ChatGPT or Claude chat. Its jobs wait for the chat (`generation::chat`); here the teacher
//! gets the prompt to copy - all waiting materials in one, or one job on request - and pastes the
//! chat's answer back. A pack answer is split per material and each part runs through the same
//! checks as a model's answer; what was missing or refused waits for the next paste.

use super::access::{DesignView, load, view};
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::generation::client::{Caller, call};
use crate::routes::lesson_suggest::gateway_error;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, Query, State};
use db::studio::chat::Waiting;
use domain::studio::chat::{MAX_PASTE, read, split};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

/// Which waiting job (none: all waiting materials, or the first job).
#[derive(Deserialize)]
pub struct Which {
    #[serde(default)]
    job: Option<Uuid>,
}

/// The prompt for the teacher's chat.
#[derive(Serialize)]
pub struct ChatPrompt {
    /// The jobs waiting for the chat.
    pub waiting: Vec<Waiting>,
    /// The jobs this prompt is for.
    pub jobs: Vec<Uuid>,
    /// All waiting materials in one prompt.
    pub pack: bool,
    /// The text to copy (`None`: nothing waits).
    pub text: Option<String>,
}

/// The jobs one prompt (and its answer) is for: the one asked for; all waiting materials when
/// several wait; else the first waiting job.
fn chosen(waiting: &[Waiting], job: Option<Uuid>) -> ApiResult<Vec<&Waiting>> {
    if let Some(id) = job {
        return waiting
            .iter()
            .find(|w| w.id == id)
            .map(|w| vec![w])
            .ok_or(ApiError::bad("chat_not_waiting"));
    }
    let materials: Vec<&Waiting> = waiting.iter().filter(|w| w.stage == "material").collect();
    Ok(match materials.len() {
        n if n > 1 && n == waiting.len() => materials,
        _ => waiting.iter().take(1).collect(),
    })
}

async fn waiting(state: &AppState, school_id: Uuid, id: Uuid) -> ApiResult<Vec<Waiting>> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let w = db::studio::chat::waiting(&mut tx, id).await?;
    tx.commit().await?;
    Ok(w)
}

/// "Kopiuj polecenie": the prompt of the waiting jobs.
pub async fn prompt(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Query(q): Query<Which>,
) -> ApiResult<Json<ChatPrompt>> {
    let (school_id, _) = load(&state, &cu, id).await?;
    let all = waiting(&state, school_id, id).await?;
    let jobs = chosen(&all, q.job)?;
    let ids: Vec<Uuid> = jobs.iter().map(|w| w.id).collect();
    let pack = jobs.len() > 1;
    let text = match jobs.as_slice() {
        [] => None,
        [one] if !pack => {
            let mut path = one.path.replacen("/v1/tasks/", "/v1/prompts/", 1);
            // "Asystent zada najpierw pytania" in chat mode: the chat asks them in the conversation.
            if one.instruction.get("chat_questions") == Some(&Value::Bool(true)) {
                path.push_str("?questions=true");
            }
            Some(ask_gateway(&state, school_id, &path, &one.task).await?)
        }
        many => {
            let tasks: Vec<&Value> = many.iter().map(|w| &w.task).collect();
            let body = json!({ "tasks": tasks });
            Some(ask_gateway(&state, school_id, "/v1/prompts/studio-pack", &body).await?)
        }
    };
    Ok(Json(ChatPrompt {
        waiting: all,
        jobs: ids,
        pack,
        text,
    }))
}

/// The prompt text the gateway builds for a task (Phase 22, B5: also the year plan's).
pub(crate) async fn ask_gateway(
    state: &AppState,
    school_id: Uuid,
    path: &str,
    body: &Value,
) -> ApiResult<String> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let code = db::licences::covering_code(&mut tx, school_id, &state.keys, (state.today)())
        .await?
        .ok_or(ApiError::LOCKED)?;
    tx.commit().await?;
    let r: Value = call(state, path, &Caller::licence(code), body)
        .await
        .map_err(gateway_error)?;
    r["text"]
        .as_str()
        .map(str::to_string)
        .ok_or(ApiError::INTERNAL)
}

/// The pasted answer.
#[derive(Deserialize)]
pub struct PasteReq {
    text: String,
    #[serde(default)]
    job: Option<Uuid>,
}

/// What the paste gave: the materials (or jobs) taken and those still waiting.
#[derive(Serialize)]
pub struct Pasted {
    /// Material codes (the stage for other jobs) taken for checking.
    pub taken: Vec<String>,
    /// Material codes the answer did not have.
    pub missing: Vec<String>,
}

fn label(w: &Waiting) -> String {
    w.kind.clone().unwrap_or_else(|| w.stage.clone())
}

/// "Wklej odpowiedź": the chat's answer for the waiting jobs.
pub async fn paste(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<PasteReq>,
) -> ApiResult<Json<Pasted>> {
    if req.text.len() > MAX_PASTE {
        return Err(ApiError::bad("paste_too_long"));
    }
    let answer = read(&req.text).map_err(|e| ApiError::bad(e.code()))?;
    let (school_id, _) = load(&state, &cu, id).await?;
    let all = waiting(&state, school_id, id).await?;
    let jobs = chosen(&all, req.job)?;
    if jobs.is_empty() {
        return Err(ApiError::bad("chat_not_waiting"));
    }
    // Material jobs take their part of a pack; another job (a proposal) takes the whole answer.
    let kinds: Vec<Option<&str>> = jobs
        .iter()
        .map(|w| w.kind.as_deref().filter(|_| w.stage == "material"))
        .collect();
    let parts = split(&answer, &kinds);
    let mut out = Pasted {
        taken: Vec::new(),
        missing: Vec::new(),
    };
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    for (w, part) in jobs.iter().zip(parts) {
        match part {
            Some(p) if db::studio::chat::answer(&mut tx, w.id, &p.to_string()).await? => {
                out.taken.push(label(w))
            }
            _ => out.missing.push(label(w)),
        }
    }
    if out.taken.is_empty() {
        return Err(ApiError::bad("paste_no_material"));
    }
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "studio_paste",
        json!({ "design_id": id, "taken": out.taken, "missing": out.missing,
            "bytes": req.text.len() }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(out))
}

/// The mode.
#[derive(Deserialize)]
pub struct ModeReq {
    chat: bool,
}

/// "Przygotuj w ChatGPT / Claude" for this lesson, or back to the AI assistant (the waiting jobs
/// then go to the assistant).
pub async fn mode(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<ModeReq>,
) -> ApiResult<Json<DesignView>> {
    let (school_id, _) = load(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::studio::chat::set_mode(&mut tx, id, req.chat).await?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "studio_chat_mode",
        json!({ "design_id": id, "chat": req.chat }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(view(&state, school_id, id).await?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(stage: &str, kind: Option<&str>) -> Waiting {
        Waiting {
            id: Uuid::new_v4(),
            stage: stage.into(),
            kind: kind.map(str::to_string),
            path: String::new(),
            task: Value::Null,
            instruction: Value::Null,
            chat_error: None,
        }
    }

    #[test]
    fn test_several_materials_make_a_pack_and_one_job_is_asked_alone() {
        let all = vec![w("material", Some("note")), w("material", Some("examples"))];
        assert_eq!(chosen(&all, None).unwrap().len(), 2);
        assert_eq!(chosen(&all, Some(all[1].id)).unwrap()[0].id, all[1].id);
        assert!(chosen(&all, Some(Uuid::new_v4())).is_err());
        let mixed = vec![w("item", Some("worksheet")), w("material", Some("note"))];
        assert_eq!(chosen(&mixed, None).unwrap()[0].id, mixed[0].id);
        assert_eq!(chosen(&mixed, None).unwrap().len(), 1);
        assert!(chosen(&[], None).unwrap().is_empty());
    }
}

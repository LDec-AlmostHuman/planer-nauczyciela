//! Phase 22 (B5, the pilot teacher's prototype: the rozkład prepared in the teacher's own ChatGPT or Claude
//! chat): the year plan's jobs - the outline, the lessons of each dział, the fill of an imported
//! rozkład - wait for the chat (`generation::chat`, `db::plan_chat`) as the studio's do. Here the
//! teacher gets the prompt to copy - every waiting dział in one, or one job on request - and
//! pastes the chat's answer back. An answer for several działy is split per dział (`dzial_N`)
//! and each part runs through the same checks as a model's; what was missing or refused waits
//! for the next paste. 2026-12-11: the unit materials of the działy too (`materialy_N`) - they
//! may wait with a dział's lessons, so a prompt for several is only ever of one kind.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::programme_access::{ProgrammeView, owned, view};
use crate::routes::studio::chat::ask_gateway;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, Query, State};
use db::plan_chat::Waiting;
use domain::studio::chat::{MAX_PASTE, read, split};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

/// Which waiting job (none: every waiting dział, or the first job).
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
    /// Every waiting dział in one prompt.
    pub pack: bool,
    /// The text to copy (`None`: nothing waits).
    pub text: Option<String>,
}

/// The field of a dział in an answer for several, as the gateway asks for it: "dzial_3" for its
/// lessons (`pipeline::unit_key`), "materialy_3" for its unit materials
/// (`pipeline::materials::materials_key`).
fn key(w: &Waiting) -> Option<String> {
    let i = w.unit_index?;
    match w.stage.as_str() {
        "outline" => None,
        "materials" => Some(format!("materialy_{i}")),
        // Phase 25 B6 (`pipeline::requirements_run::requirements_key`).
        "requirements" => Some(format!("wymagania_{i}")),
        _ => Some(format!("dzial_{i}")),
    }
}

/// The gateway's prompt for several waiting działy of one kind.
fn pack_path(w: &Waiting) -> &'static str {
    match w.stage.as_str() {
        "materials" => "/v1/prompts/materials-pack",
        // Phase 25 B6: the requirements of a plan moved onto the new podstawa.
        "requirements" => "/v1/prompts/requirements-pack",
        _ => "/v1/prompts/lessons-pack",
    }
}

/// The jobs one prompt (and its answer) is for: the one asked for; every waiting dział when
/// several of one kind wait and nothing else; else the first waiting job (the outline first).
fn chosen(waiting: &[Waiting], job: Option<Uuid>) -> ApiResult<Vec<&Waiting>> {
    if let Some(id) = job {
        return waiting
            .iter()
            .find(|w| w.id == id)
            .map(|w| vec![w])
            .ok_or(ApiError::bad("chat_not_waiting"));
    }
    let units: Vec<&Waiting> = waiting.iter().filter(|w| key(w).is_some()).collect();
    let one_kind = units.windows(2).all(|p| pack_path(p[0]) == pack_path(p[1]));
    Ok(match units.len() {
        n if n > 1 && n == waiting.len() && one_kind => units,
        _ => waiting.iter().take(1).collect(),
    })
}

async fn waiting(state: &AppState, school_id: Uuid, id: Uuid) -> ApiResult<Vec<Waiting>> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let w = db::plan_chat::waiting(&mut tx, id).await?;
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
    let (p, _) = owned(&state, &cu, id).await?;
    let all = waiting(&state, p.school_id, id).await?;
    let jobs = chosen(&all, q.job)?;
    let ids: Vec<Uuid> = jobs.iter().map(|w| w.id).collect();
    let pack = jobs.len() > 1;
    let text = match jobs.as_slice() {
        [] => None,
        [one] => {
            let path = one.path.replacen("/v1/tasks/", "/v1/prompts/", 1);
            Some(ask_gateway(&state, p.school_id, &path, &one.task).await?)
        }
        many => {
            let tasks: Vec<&Value> = many.iter().map(|w| &w.task).collect();
            let body = json!({ "tasks": tasks });
            Some(ask_gateway(&state, p.school_id, pack_path(many[0]), &body).await?)
        }
    };
    Ok(Json(ChatPrompt {
        waiting: all,
        jobs: ids,
        pack,
        text,
    }))
}

/// The pasted answer.
#[derive(Deserialize)]
pub struct PasteReq {
    text: String,
    #[serde(default)]
    job: Option<Uuid>,
}

/// What the paste gave: the jobs taken for checking and those the answer did not have, as
/// "outline" or "dzial_N".
#[derive(Serialize)]
pub struct Pasted {
    /// Taken.
    pub taken: Vec<String>,
    /// Missing from the answer.
    pub missing: Vec<String>,
}

fn label(w: &Waiting) -> String {
    key(w).unwrap_or_else(|| w.stage.clone())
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
    let (p, _) = owned(&state, &cu, id).await?;
    let all = waiting(&state, p.school_id, id).await?;
    let jobs = chosen(&all, req.job)?;
    if jobs.is_empty() {
        return Err(ApiError::bad("chat_not_waiting"));
    }
    // A dział takes its field of an answer for several (or the whole answer when it is alone).
    let keys: Vec<Option<String>> = jobs.iter().map(|w| key(w)).collect();
    let kinds: Vec<Option<&str>> = keys.iter().map(|k| k.as_deref()).collect();
    let parts = split(&answer, &kinds);
    let mut out = Pasted {
        taken: Vec::new(),
        missing: Vec::new(),
    };
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    for (w, part) in jobs.iter().zip(parts) {
        match part {
            Some(v) if db::plan_chat::answer(&mut tx, w.id, &v.to_string()).await? => {
                out.taken.push(label(w))
            }
            _ => out.missing.push(label(w)),
        }
    }
    if out.taken.is_empty() {
        return Err(ApiError::bad("paste_no_unit"));
    }
    db::audit::record(
        &mut tx,
        Some(p.school_id),
        Some(cu.user.id),
        "plan_paste",
        json!({ "programme_id": id, "taken": out.taken, "missing": out.missing,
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

/// "Przygotuj w ChatGPT / Claude" for this plan, or back to the AI assistant (the waiting jobs
/// then go to the assistant).
pub async fn mode(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<ModeReq>,
) -> ApiResult<Json<ProgrammeView>> {
    let (p, class) = owned(&state, &cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    db::plan_chat::set_mode(&mut tx, id, req.chat).await?;
    db::audit::record(
        &mut tx,
        Some(p.school_id),
        Some(cu.user.id),
        "plan_chat_mode",
        json!({ "programme_id": id, "chat": req.chat }),
    )
    .await?;
    let p = db::programmes::get(&mut tx, id)
        .await?
        .ok_or(ApiError::INTERNAL)?;
    tx.commit().await?;
    Ok(Json(view(&state, p, &class).await?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(stage: &str, unit: Option<i32>) -> Waiting {
        Waiting {
            id: Uuid::new_v4(),
            stage: stage.into(),
            unit_index: unit,
            path: String::new(),
            task: Value::Null,
            chat_error: None,
        }
    }

    #[test]
    fn test_several_dzialy_make_one_prompt_and_the_outline_goes_alone() {
        let all = vec![w("lessons", Some(1)), w("lessons", Some(2))];
        assert_eq!(chosen(&all, None).unwrap().len(), 2);
        assert_eq!(chosen(&all, Some(all[1].id)).unwrap()[0].id, all[1].id);
        assert!(chosen(&all, Some(Uuid::new_v4())).is_err());
        assert_eq!(key(&all[1]).as_deref(), Some("dzial_2"));
        let outline = vec![w("outline", None)];
        assert_eq!(chosen(&outline, None).unwrap().len(), 1);
        assert_eq!(label(&outline[0]), "outline");
        assert!(chosen(&[], None).unwrap().is_empty());
    }

    /// 2026-12-11: the unit materials have their own fields and their own pack; with a dział's
    /// lessons waiting as well, one job at a time.
    #[test]
    fn test_unit_materials_wait_in_their_own_pack() {
        let all = vec![w("materials", Some(1)), w("materials", Some(2))];
        let got = chosen(&all, None).unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(key(got[1]).as_deref(), Some("materialy_2"));
        assert_eq!(pack_path(got[0]), "/v1/prompts/materials-pack");
        let mixed = vec![w("materials", Some(1)), w("lessons", Some(2))];
        assert_eq!(chosen(&mixed, None).unwrap().len(), 1);
        assert_eq!(pack_path(&w("fill", Some(1))), "/v1/prompts/lessons-pack");
    }

    /// Phase 25 B6: the requirements of a moved plan have their own fields and pack.
    #[test]
    fn test_the_requirements_wait_in_their_own_pack() {
        let all = vec![w("requirements", Some(1)), w("requirements", Some(3))];
        let got = chosen(&all, None).unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(key(got[1]).as_deref(), Some("wymagania_3"));
        assert_eq!(pack_path(got[0]), "/v1/prompts/requirements-pack");
        let mixed = vec![w("requirements", Some(1)), w("lessons", Some(2))];
        assert_eq!(chosen(&mixed, None).unwrap().len(), 1);
    }
}

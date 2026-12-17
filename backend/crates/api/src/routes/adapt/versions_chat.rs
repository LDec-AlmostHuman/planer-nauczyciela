//! Step A3 in the teacher's own ChatGPT or Claude chat: the versions wait (`paste`), the teacher
//! copies one prompt for all of them (or for one pupil) and pastes the answer back. The answer has
//! a field per version, named by a code that says nothing about the pupil; every material in it
//! goes through the same checks as a model's. What was missing or refused waits for the next paste.

use super::versions::{VersionsView, own, view};
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::generation::client::{Caller, Refusal, send};
use crate::generation::version::{lesson, missing, needs, with_kind};
use crate::routes::lesson_suggest::gateway_error;
use crate::routes::studio::chat::ask_gateway;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, Query, State};
use db::adapt::versions::{Of, Version};
use db::adapt::{profiles, version_queue, versions};
use db::studio::designs::Design;
use domain::ClassData;
use domain::adapt::version::{PackPupil, VersionPack, VersionResult, VersionTask, kinds, of_kind};
use domain::studio::chat::{MAX_PASTE, read};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use uuid::Uuid;

/// The version's field in the chat's answer.
pub(super) fn code(v: &Version) -> String {
    format!("wersja_{}", &v.id.simple().to_string()[..8])
}

/// One pupil only; none - every waiting version.
#[derive(Deserialize)]
pub struct Which {
    #[serde(default)]
    pub(super) number: Option<i16>,
}

/// The lesson's waiting versions with what their prompt and checks need.
struct Waiting {
    school_id: Uuid,
    design: Design,
    class_id: Uuid,
    class: ClassData,
    study: Value,
    list: Vec<Version>,
}

async fn waiting(
    state: &AppState,
    cu: &CurrentUser,
    id: Uuid,
    number: Option<i16>,
) -> ApiResult<Waiting> {
    let (school_id, design, class_id) = own(state, cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let class = db::classes::get(&mut tx, class_id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let study = versions::study(&mut tx, id).await?.unwrap_or(json!([]));
    let mut list = versions::all(&mut tx, Of::Lesson(id)).await?;
    if let Some(n) = number {
        let seats = profiles::of_class(&mut tx, class_id).await?;
        let seat = seats.iter().find(|p| p.number == n).map(|p| p.seat_id);
        list.retain(|v| Some(v.seat_id) == seat);
    }
    tx.commit().await?;
    list.retain(|v| v.status == "paste");
    Ok(Waiting {
        school_id,
        design,
        class_id,
        class,
        study,
        list,
    })
}

/// The prompt to copy; `None` - nothing waits for the chat.
#[derive(Serialize)]
pub struct ChatPrompt {
    /// How many versions it asks for.
    pub versions: usize,
    /// The text.
    pub text: Option<String>,
}

/// `GET /api/studio/designs/{id}/versions/chat`.
pub async fn prompt(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Query(q): Query<Which>,
) -> ApiResult<Json<ChatPrompt>> {
    let w = waiting(&state, &cu, id, q.number).await?;
    if w.list.is_empty() {
        return Ok(Json(ChatPrompt {
            versions: 0,
            text: None,
        }));
    }
    // Only the materials some of these versions still miss (after an answer taken in part).
    let left: Vec<String> = kinds(&w.study)
        .into_iter()
        .filter(|k| w.list.iter().any(|v| missing(&w.study, v).contains(k)))
        .collect();
    let study: Vec<Value> = left
        .iter()
        .filter_map(|k| Some(json!({ "kind": k, "content": of_kind(&w.study, k)? })))
        .collect();
    let pack = VersionPack {
        lesson: lesson(&w.design, &w.class),
        study: Value::Array(study),
        pupils: w
            .list
            .iter()
            .map(|v| PackPupil {
                code: code(v),
                pupil: needs(v),
            })
            .collect(),
    };
    let body = serde_json::to_value(&pack).map_err(|_| ApiError::INTERNAL)?;
    let text = ask_gateway(&state, w.school_id, "/v1/prompts/studio-versions", &body).await?;
    Ok(Json(ChatPrompt {
        versions: w.list.len(),
        text: Some(text),
    }))
}

/// The chat's answer.
#[derive(Deserialize)]
pub struct PasteReq {
    pub(super) text: String,
    #[serde(default)]
    pub(super) number: Option<i16>,
}

/// What the paste gave.
#[derive(Serialize)]
pub struct Pasted {
    /// Versions complete now.
    pub done: usize,
    /// Versions still waiting (missing in the answer, or a material refused).
    pub waiting: usize,
    /// The list after it.
    pub list: VersionsView,
}

/// The answer's object for a version: its own field, or - one version asked for and answered
/// without the code around it - the whole answer.
pub(super) fn part<'a>(
    answer: &'a Map<String, Value>,
    v: &Version,
    alone: bool,
) -> Option<&'a Map<String, Value>> {
    match answer.get(&code(v)) {
        Some(Value::Object(o)) => Some(o),
        _ if alone => Some(answer),
        _ => None,
    }
}

/// `POST /api/studio/designs/{id}/versions/chat`.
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
    let w = waiting(&state, &cu, id, req.number).await?;
    if w.list.is_empty() {
        return Err(ApiError::bad("chat_not_waiting"));
    }
    let mut tx = db::tenant_tx(&state.db, w.school_id).await?;
    let licence = db::licences::covering_code(&mut tx, w.school_id, &state.keys, (state.today)())
        .await?
        .ok_or(ApiError::LOCKED)?;
    tx.commit().await?;
    let caller = Caller::licence(licence);
    let (mut done, mut found) = (0, false);
    for v in &w.list {
        let Some(o) = part(&answer, v, w.list.len() == 1) else {
            continue;
        };
        let mut made = v.materials.clone();
        let mut reason = None;
        for kind in missing(&w.study, v) {
            let Some(content) = o.get(&kind).filter(|c| c.is_object()) else {
                continue;
            };
            found = true;
            let task = VersionTask {
                lesson: lesson(&w.design, &w.class),
                source: of_kind(&w.study, &kind).cloned().unwrap_or_default(),
                kind: kind.clone(),
                pupil: needs(v),
            };
            let body = json!({ "task": task, "answer": content.to_string() });
            match send::<_, VersionResult>(&state, "/v1/paste/studio-version", &caller, None, &body)
                .await
            {
                Ok(r) => made = with_kind(&w.study, &made, &kind, r.content),
                Err(Refusal::Answer(422, b)) if b["error"] == "paste_invalid" => {
                    let why = b["detail"].as_str().unwrap_or_default();
                    reason = Some(format!("{kind}: {why}"));
                }
                Err(r) => return Err(gateway_error(r.error())),
            }
        }
        let all = kinds(&made).len() == kinds(&w.study).len();
        let mut tx = db::tenant_tx(&state.db, w.school_id).await?;
        if all {
            version_queue::made(&mut tx, v.id, &made, true, (0, 0)).await?;
            done += 1;
        } else {
            version_queue::refuse(&mut tx, v.id, &made, reason.as_deref()).await?;
        }
        tx.commit().await?;
    }
    if !found {
        return Err(ApiError::bad("paste_no_versions"));
    }
    let mut tx = db::tenant_tx(&state.db, w.school_id).await?;
    db::audit::record(
        &mut tx,
        Some(w.school_id),
        Some(cu.user.id),
        "pupil_versions_paste",
        json!({ "design_id": id, "done": done, "bytes": req.text.len() }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(Pasted {
        done,
        waiting: w.list.len() - done,
        list: view(&state, &cu, w.school_id, &w.design, w.class_id).await?,
    }))
}

//! Step A5 in the teacher's own ChatGPT or Claude chat: one prompt with each group's tasks and the
//! waiting pupils, a field per version in the answer (as `versions_chat.rs` for lessons). The
//! answer is checked here task by task: a good one is kept, the rest waits for the next paste.

use super::homework_versions::{HomeworkVersions, good_tasks, group, own, view};
use super::versions_chat::{ChatPrompt, PasteReq, Which, code, part};
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::generation::version::{homework_lesson, is_test, needs};
use crate::routes::studio::chat::ask_gateway;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, Query, State};
use db::adapt::versions::{Of, Version};
use db::adapt::{profiles, version_queue, versions};
use db::homework::assignments::Homework;
use domain::adapt::task_version::{
    PackGroup, PackTaker, TasksPack, materials, merge, missing, of_content, own_tasks, source,
};
use domain::adapt::version::PackPupil;
use domain::homework::task::Built;
use domain::studio::chat::{MAX_PASTE, read};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use uuid::Uuid;

/// The homework's versions that wait for the chat, each with its pupil's register number.
async fn waiting(
    state: &AppState,
    school_id: Uuid,
    h: &Homework,
    number: Option<i16>,
) -> ApiResult<Vec<(i16, Version)>> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let seats = profiles::of_class(&mut tx, h.class_id).await?;
    let list = versions::all(&mut tx, Of::Homework(h.id)).await?;
    tx.commit().await?;
    Ok(list
        .into_iter()
        .filter(|v| v.status == "paste")
        .filter_map(|v| {
            let n = seats.iter().find(|p| p.seat_id == v.seat_id)?.number;
            number.is_none_or(|w| w == n).then_some((n, v))
        })
        .collect())
}

/// `GET /api/classes/{id}/homework/{hid}/versions/chat`.
pub async fn prompt(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id)): Path<(Uuid, Uuid)>,
    Query(q): Query<Which>,
) -> ApiResult<Json<ChatPrompt>> {
    let (school_id, h, b) = own(&state, &cu, class_id, id).await?;
    let list = waiting(&state, school_id, &h, q.number).await?;
    if list.is_empty() {
        return Ok(Json(ChatPrompt {
            versions: 0,
            text: None,
        }));
    }
    // Of each group only the tasks some of its pupils still miss (after an answer taken in part).
    let mut left: BTreeMap<String, (i16, Vec<u16>)> = BTreeMap::new();
    for (n, v) in &list {
        let (name, tasks, _) = group(&b, *n);
        let e = left.entry(name.to_string()).or_insert((*n, vec![]));
        e.1.extend(missing(tasks, &own_tasks(&v.materials)));
    }
    let groups = left
        .into_iter()
        .map(|(name, (n, only))| {
            let (_, tasks, key) = group(&b, n);
            PackGroup {
                name,
                source: source(tasks, key, is_test(&h.source), &only),
            }
        })
        .collect();
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let class = db::classes::get(&mut tx, class_id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    let pack = TasksPack {
        lesson: homework_lesson(&h.title, &class),
        groups,
        pupils: list
            .iter()
            .map(|(n, v)| PackTaker {
                who: PackPupil {
                    code: code(v),
                    pupil: needs(v),
                },
                group: group(&b, *n).0.to_string(),
            })
            .collect(),
    };
    let body = serde_json::to_value(&pack).map_err(|_| ApiError::INTERNAL)?;
    let text = ask_gateway(&state, school_id, "/v1/prompts/homework-versions", &body).await?;
    Ok(Json(ChatPrompt {
        versions: list.len(),
        text: Some(text),
    }))
}

/// What the paste gave.
#[derive(Serialize)]
pub struct Pasted {
    /// Versions complete now.
    pub done: usize,
    /// Versions still waiting (missing in the answer, or a task refused).
    pub waiting: usize,
    /// The list after it.
    pub list: HomeworkVersions,
}

/// One version's object of the answer into its tasks: what it has now, whether that is all of
/// them, and why a task was refused.
fn take(
    h: &Homework,
    b: &Built,
    number: i16,
    v: &Version,
    o: &Value,
) -> (Value, bool, Option<String>) {
    let had = own_tasks(&v.materials);
    let (_, tasks, _) = group(b, number);
    let todo = missing(tasks, &had);
    let mut new = of_content(o);
    // The chat may repeat tasks taken before.
    new.retain(|t| todo.contains(&t.n));
    let (good, reason) = good_tasks(h, b, number, new);
    let all = merge(&had, good);
    let whole = missing(tasks, &all).is_empty();
    (materials(&all), whole, reason)
}

/// `POST /api/classes/{id}/homework/{hid}/versions/chat`.
pub async fn paste(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id)): Path<(Uuid, Uuid)>,
    Json(req): Json<PasteReq>,
) -> ApiResult<Json<Pasted>> {
    if req.text.len() > MAX_PASTE {
        return Err(ApiError::bad("paste_too_long"));
    }
    let answer = read(&req.text).map_err(|e| ApiError::bad(e.code()))?;
    let (school_id, h, b) = own(&state, &cu, class_id, id).await?;
    let list = waiting(&state, school_id, &h, req.number).await?;
    if list.is_empty() {
        return Err(ApiError::bad("chat_not_waiting"));
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    db::licences::covering_code(&mut tx, school_id, &state.keys, (state.today)())
        .await?
        .ok_or(ApiError::LOCKED)?;
    let (mut done, mut found) = (0, false);
    for (n, v) in &list {
        let Some(o) = part(&answer, v, list.len() == 1).filter(|o| o.contains_key("tasks")) else {
            continue;
        };
        found = true;
        let (made, whole, reason) = take(&h, &b, *n, v, &Value::Object(o.clone()));
        if whole {
            version_queue::made(&mut tx, v.id, &made, true, (0, 0)).await?;
            done += 1;
        } else {
            version_queue::refuse(&mut tx, v.id, &made, reason.as_deref()).await?;
        }
    }
    if !found {
        return Err(ApiError::bad("paste_no_versions"));
    }
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "pupil_versions_paste",
        json!({ "homework_id": id, "done": done, "bytes": req.text.len() }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(Pasted {
        done,
        waiting: list.len() - done,
        list: view(&state, &cu, school_id, &h).await?,
    }))
}

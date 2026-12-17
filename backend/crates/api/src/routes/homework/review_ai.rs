//! Phase 23 Stage 2, step H5 (the user's decision 2026-12-11: "AI drafts, teacher decides"): the
//! assistant's draft of a handed-in work's grade. With a model (the gateway's, the school's or the
//! teacher's own key) "Zaproponuj ocenę" asks it directly; with the teacher's own ChatGPT or Claude
//! chat the teacher copies the prompt and pastes the answer back. Either way the draft is checked
//! against the tasks (points within range, the automatic check kept), kept with the work, and only
//! fills the teacher's form - nothing reaches the pupil until the teacher returns the grade.
//! The pupil's answers go out PII-scrubbed; no name and no register number go out at all.

use super::review::one_work;
use super::teacher::{built, load};
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::generation::client::{Caller, GatewayError, Refusal, call_job, send};
use crate::generation::pii::scrub;
use crate::routes::class_access::load_owned;
use crate::routes::lesson_suggest::gateway_error;
use crate::routes::studio::chat::ask_gateway;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use db::homework::submissions::Submission;
use domain::ClassData;
use domain::homework::grading::{self, GradeDraft, GradeResult, GradeTask};
use domain::homework::task::{Built, Checked, max_points};
use domain::studio::chat::{MAX_PASTE, read};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use uuid::Uuid;

/// A handed-in work with everything its draft needs.
struct Work {
    school_id: Uuid,
    class: ClassData,
    b: Built,
    title: String,
    s: Submission,
}

async fn handed_in(
    state: &AppState,
    cu: &CurrentUser,
    class_id: Uuid,
    id: Uuid,
    sid: Uuid,
) -> ApiResult<Work> {
    if !state.config.homework {
        return Err(ApiError::NOT_FOUND);
    }
    let class = load_owned(state, cu, class_id).await?;
    let school_id = cu.school_id().ok_or(ApiError::FORBIDDEN)?;
    let h = load(state, school_id, class_id, id).await?;
    let b = built(&h)?;
    let (_, s) = one_work(state, school_id, &h, &b, sid).await?;
    if s.submitted_at.is_none() {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "homework_not_submitted",
        ));
    }
    Ok(Work {
        school_id,
        class,
        b,
        title: h.title,
        s,
    })
}

/// The gateway task: subject, class, the tasks with the key and the (scrubbed) answers.
fn task(w: &Work) -> GradeTask {
    let tasks = &super::pupil_work::seen(&w.b, &w.s)[..];
    let key =
        w.b.key
            .iter()
            .find(|k| k.name == w.s.variant)
            .map_or(&[][..], |k| k.items.as_slice());
    let checked: Vec<Checked> =
        w.s.checked
            .clone()
            .and_then(|c| serde_json::from_value(c).ok())
            .unwrap_or_default();
    let empty = Map::new();
    let mut items = grading::items(
        tasks,
        key,
        w.s.answers.as_object().unwrap_or(&empty),
        &checked,
    );
    for i in &mut items {
        i.answer = scrub(&i.answer);
    }
    let input = &w.class.input;
    GradeTask {
        subject: catalog::pl::class_subject(&input.subject, input.subject_name.as_deref())
            .to_string(),
        class: format!(
            "{}, klasa {}",
            catalog::pl::school_type(&input.school_type),
            input.grade
        ),
        title: scrub(&w.title),
        intro: scrub(&w.b.intro),
        items,
    }
}

/// Keep the draft with the work and give it in the grade form's shape.
async fn keep(state: &AppState, w: &Work, draft: &GradeDraft) -> ApiResult<Json<Value>> {
    let max = max_points(super::pupil_work::tasks_of(&w.b, &w.s.variant));
    let (total, mark) = grading::total(draft, max, &w.b.scale);
    let notes: Map<String, Value> = draft
        .tasks
        .iter()
        .filter(|t| !t.note.is_empty())
        .map(|t| (t.n.to_string(), json!(t.note)))
        .collect();
    let points: Map<String, Value> = draft
        .tasks
        .iter()
        .map(|t| (t.n.to_string(), json!(t.points)))
        .collect();
    let view = json!({ "feedback": draft.feedback, "mark": mark, "notes": notes, "points": points, "total": total });
    let mut tx = db::tenant_tx(&state.db, w.school_id).await?;
    db::homework::submissions::set_draft(&mut tx, w.s.id, &view).await?;
    tx.commit().await?;
    Ok(Json(view))
}

/// Which progress id the page follows (`/api/progress/{id}`).
#[derive(Deserialize, Default)]
pub struct DraftReq {
    #[serde(default)]
    progress_id: Option<Uuid>,
}

/// `POST /api/classes/{id}/homework/{hid}/work/{sid}/draft` - "Zaproponuj ocenę" with a model.
pub async fn draft(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id, sid)): Path<(Uuid, Uuid, Uuid)>,
    body: Option<Json<DraftReq>>,
) -> ApiResult<Json<Value>> {
    let w = handed_in(&state, &cu, class_id, id, sid).await?;
    let mut tx = db::tenant_tx(&state.db, w.school_id).await?;
    if crate::ai::is_chat(&mut tx, &state.config.kit_ai, w.school_id, cu.user.id).await? {
        return Err(ApiError::new(StatusCode::CONFLICT, "ai_chat"));
    }
    let code = db::licences::covering_code(&mut tx, w.school_id, &state.keys, (state.today)())
        .await?
        .ok_or(ApiError::LOCKED)?;
    let ai = crate::ai::route_for(
        &mut tx,
        &state.config.ai_key_secret,
        &state.config.kit_ai,
        w.school_id,
        Some(cu.user.id),
    )
    .await
    .map_err(|e| match e {
        crate::ai::RouteError::KeyMissing => gateway_error(GatewayError::KeyMissing),
        crate::ai::RouteError::Db => ApiError::INTERNAL,
    })?;
    tx.commit().await?;
    let pid = body.and_then(|b| b.0.progress_id).map(|u| u.to_string());
    let r: GradeResult = call_job(
        &state,
        "/v1/tasks/homework-grade",
        &Caller { code, ai },
        pid.as_deref(),
        &task(&w),
    )
    .await
    .map_err(gateway_error)?;
    keep(&state, &w, &r.draft).await
}

/// `GET /api/classes/{id}/homework/{hid}/work/{sid}/prompt` - what the teacher copies into the chat.
pub async fn prompt(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id, sid)): Path<(Uuid, Uuid, Uuid)>,
) -> ApiResult<Json<Value>> {
    let w = handed_in(&state, &cu, class_id, id, sid).await?;
    let body = serde_json::to_value(task(&w)).map_err(|_| ApiError::INTERNAL)?;
    let text = ask_gateway(&state, w.school_id, "/v1/prompts/homework-grade", &body).await?;
    Ok(Json(json!({ "text": text })))
}

/// The chat's answer.
#[derive(Deserialize)]
pub struct PasteReq {
    text: String,
}

/// `POST /api/classes/{id}/homework/{hid}/work/{sid}/paste` - the chat's answer as the draft.
pub async fn paste(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, id, sid)): Path<(Uuid, Uuid, Uuid)>,
    Json(req): Json<PasteReq>,
) -> ApiResult<Json<Value>> {
    if req.text.len() > MAX_PASTE {
        return Err(ApiError::bad("paste_too_long"));
    }
    let answer = read(&req.text).map_err(|e| ApiError::bad(e.code()))?;
    let w = handed_in(&state, &cu, class_id, id, sid).await?;
    let mut tx = db::tenant_tx(&state.db, w.school_id).await?;
    let code = db::licences::covering_code(&mut tx, w.school_id, &state.keys, (state.today)())
        .await?
        .ok_or(ApiError::LOCKED)?;
    tx.commit().await?;
    let body = json!({ "task": task(&w), "answer": Value::Object(answer).to_string() });
    // The licence only: no key travels for a pasted answer.
    match send::<_, GradeResult>(
        &state,
        "/v1/paste/homework-grade",
        &Caller::licence(code),
        None,
        &body,
    )
    .await
    {
        Ok(r) => keep(&state, &w, &r.draft).await,
        Err(Refusal::Answer(422, b)) if b["error"] == "paste_invalid" => {
            Err(ApiError::bad("paste_no_grade"))
        }
        Err(r) => Err(gateway_error(r.error())),
    }
}

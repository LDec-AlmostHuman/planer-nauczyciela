//! Step A4: the summary "jak się uczy" of one pupil, made when the teacher asks - with a model, or
//! in the teacher's own chat (the prompt copied, the answer pasted back), as the draft of a grade
//! (`homework::review_ai`). The facts go out without the register number, PII-scrubbed; the answer
//! is checked against them (`domain::adapt::report::fit`) and kept for the teacher only.

use super::report::{Facts, ReportView, facts, view};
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
use db::adapt::reports::{self, Suggested};
use domain::adapt::report::{ReportDraft, ReportResult, ReportTask, enough};
use domain::adapt::version::VersionNeeds;
use domain::studio::chat::{MAX_PASTE, read};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

/// The facts and the gateway task; refused when there is nothing to say yet.
async fn task(
    state: &AppState,
    cu: &CurrentUser,
    class_id: Uuid,
    number: i16,
) -> ApiResult<(Facts, ReportTask)> {
    let f = facts(state, cu, class_id, number).await?;
    let class = load_owned(state, cu, class_id).await?;
    let c = &class.input;
    let mut t = ReportTask {
        subject: scrub(catalog::pl::class_subject(
            &c.subject,
            c.subject_name.as_deref(),
        )),
        class: format!(
            "{}, klasa {}",
            catalog::pl::school_type(&c.school_type),
            c.grade
        ),
        pupil: VersionNeeds {
            needs: f.profile.needs.clone(),
            note: scrub(&f.profile.note),
            choices: f.profile.choices,
        },
        lessons: f.told(),
        works: f.works_told(),
    };
    if !enough(&t.lessons, &t.works) {
        return Err(ApiError::new(StatusCode::CONFLICT, "report_no_data"));
    }
    for l in &mut t.lessons {
        l.topic = scrub(&l.topic);
    }
    for w in &mut t.works {
        w.title = scrub(&w.title);
        w.feedback = w.feedback.as_deref().map(scrub);
    }
    Ok((f, t))
}

/// Keep the summary; its suggestions wait for the teacher.
async fn keep(
    state: &AppState,
    cu: &CurrentUser,
    f: Facts,
    class_id: Uuid,
    draft: ReportDraft,
) -> ApiResult<Json<ReportView>> {
    let list: Vec<Suggested> = draft
        .suggestions
        .into_iter()
        .map(|s| Suggested {
            need: s.need,
            change: s.change,
            reason: s.reason,
            state: "open".into(),
        })
        .collect();
    let mut tx = db::tenant_tx(&state.db, f.school_id).await?;
    reports::save(&mut tx, f.profile.seat_id, &draft.summary, &list).await?;
    db::audit::record(
        &mut tx,
        Some(f.school_id),
        Some(cu.user.id),
        "pupil_report_made",
        json!({ "class_id": class_id, "number": f.profile.number }),
    )
    .await?;
    tx.commit().await?;
    view(state, cu, f).await
}

/// Which progress id the page follows (`/api/progress/{id}`).
#[derive(Deserialize, Default)]
pub struct DraftReq {
    #[serde(default)]
    progress_id: Option<Uuid>,
}

/// `POST /api/classes/{id}/profiles/{number}/report/draft` - the summary from a model.
pub async fn draft(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, number)): Path<(Uuid, i16)>,
    body: Option<Json<DraftReq>>,
) -> ApiResult<Json<ReportView>> {
    let (f, t) = task(&state, &cu, class_id, number).await?;
    let mut tx = db::tenant_tx(&state.db, f.school_id).await?;
    if crate::ai::is_chat(&mut tx, &state.config.kit_ai, f.school_id, cu.user.id).await? {
        return Err(ApiError::new(StatusCode::CONFLICT, "ai_chat"));
    }
    let code = db::licences::covering_code(&mut tx, f.school_id, &state.keys, (state.today)())
        .await?
        .ok_or(ApiError::LOCKED)?;
    let ai = crate::ai::route_for(
        &mut tx,
        &state.config.ai_key_secret,
        &state.config.kit_ai,
        f.school_id,
        Some(cu.user.id),
    )
    .await
    .map_err(|e| match e {
        crate::ai::RouteError::KeyMissing => gateway_error(GatewayError::KeyMissing),
        crate::ai::RouteError::Db => ApiError::INTERNAL,
    })?;
    tx.commit().await?;
    let pid = body.and_then(|b| b.0.progress_id).map(|u| u.to_string());
    let r: ReportResult = call_job(
        &state,
        "/v1/tasks/pupil-report",
        &Caller { code, ai },
        pid.as_deref(),
        &t,
    )
    .await
    .map_err(gateway_error)?;
    keep(&state, &cu, f, class_id, r.draft).await
}

/// `GET /api/classes/{id}/profiles/{number}/report/prompt` - what the teacher copies into the chat.
pub async fn prompt(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, number)): Path<(Uuid, i16)>,
) -> ApiResult<Json<Value>> {
    let (f, t) = task(&state, &cu, class_id, number).await?;
    let body = serde_json::to_value(t).map_err(|_| ApiError::INTERNAL)?;
    let text = ask_gateway(&state, f.school_id, "/v1/prompts/pupil-report", &body).await?;
    Ok(Json(json!({ "text": text })))
}

/// The chat's answer.
#[derive(Deserialize)]
pub struct PasteReq {
    text: String,
}

/// `POST /api/classes/{id}/profiles/{number}/report/paste` - the chat's answer as the summary.
pub async fn paste(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, number)): Path<(Uuid, i16)>,
    Json(req): Json<PasteReq>,
) -> ApiResult<Json<ReportView>> {
    if req.text.len() > MAX_PASTE {
        return Err(ApiError::bad("paste_too_long"));
    }
    let answer = read(&req.text).map_err(|e| ApiError::bad(e.code()))?;
    let (f, t) = task(&state, &cu, class_id, number).await?;
    let mut tx = db::tenant_tx(&state.db, f.school_id).await?;
    let code = db::licences::covering_code(&mut tx, f.school_id, &state.keys, (state.today)())
        .await?
        .ok_or(ApiError::LOCKED)?;
    tx.commit().await?;
    let body = json!({ "task": t, "answer": Value::Object(answer).to_string() });
    // The licence only: no key travels for a pasted answer.
    match send::<_, ReportResult>(
        &state,
        "/v1/paste/pupil-report",
        &Caller::licence(code),
        None,
        &body,
    )
    .await
    {
        Ok(r) => keep(&state, &cu, f, class_id, r.draft).await,
        Err(Refusal::Answer(422, b)) if b["error"] == "paste_invalid" => {
            Err(ApiError::bad("paste_no_report"))
        }
        Err(r) => Err(gateway_error(r.error())),
    }
}

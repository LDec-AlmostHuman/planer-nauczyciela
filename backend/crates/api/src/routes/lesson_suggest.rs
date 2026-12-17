//! Phase 16 (the pilot teacher, 2026-11-09): "Temat - mogę zmienić na inny i automatycznie AI zmieni całą
//! resztę?" - the teacher types a new topic in the lesson editor and asks the AI to fit the goals,
//! course, requirements and culture references to it. The answer fills the open editor only;
//! nothing is saved until the teacher saves the lesson (the assistant never changes data itself).

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::generation::client::{Caller, GatewayError, call_job};
use crate::generation::context::plan_context;
use crate::generation::pii::scrub;
use crate::routes::class_access::load_owned;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use domain::generation::LessonDraft;
use domain::lesson_suggest::{LessonSuggestResult, LessonSuggestTask};
use serde::Deserialize;
use uuid::Uuid;

/// Suggestion request: the new topic.
#[derive(Deserialize)]
pub struct SuggestReq {
    topic: String,
    /// Id the page asks the live progress under (2026-11-10, `/api/progress/{id}`).
    #[serde(default)]
    progress_id: Option<Uuid>,
}

/// Suggest the lesson for a new topic (owner of the class only; synchronous AI call).
pub async fn suggest(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<SuggestReq>,
) -> ApiResult<Json<LessonDraft>> {
    let school_id = cu.school_id().ok_or(ApiError::FORBIDDEN)?;
    let topic = req.topic.trim();
    if topic.is_empty() || topic.chars().count() > 300 {
        return Err(ApiError::bad("invalid_lesson"));
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let lesson = db::lessons::get(&mut tx, id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let programme = db::programmes::get(&mut tx, lesson.programme_id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    let class = load_owned(&state, &cu, programme.class_id).await?;
    let outline = programme.outline.clone().ok_or(ApiError::NOT_FOUND)?;
    let schedule = calendar::compute(&class.input.calendar).map_err(|_| ApiError::INTERNAL)?;
    let (mut context, _) = plan_context(&class, &schedule, &programme);
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    context.podstawa = crate::podstawa::for_class(&mut tx, &(&class).into()).await?;
    let neighbours = db::lessons::list(&mut tx, programme.id)
        .await?
        .into_iter()
        .filter(|l| l.unit_index == lesson.unit_index && l.id != lesson.id)
        .map(|l| l.topic)
        .collect();
    let code = db::licences::covering_code(&mut tx, school_id, &state.keys, (state.today)())
        .await?
        .ok_or(ApiError::LOCKED)?;
    // Phase 21: the teacher's own AI assistant (else the school's, else the gateway's model).
    let ai = crate::ai::route_for(
        &mut tx,
        &state.config.ai_key_secret,
        &state.config.kit_ai,
        school_id,
        Some(class.teacher_id),
    )
    .await
    .map_err(|e| match e {
        crate::ai::RouteError::KeyMissing => gateway_error(GatewayError::KeyMissing),
        crate::ai::RouteError::Db => ApiError::INTERNAL,
    })?;
    tx.commit().await?;
    let caller = Caller { code, ai };
    let task_podstawa = context.podstawa.clone();
    let task = LessonSuggestTask {
        context,
        prompt: scrub(&programme.prompt),
        outline,
        unit_index: lesson.unit_index.max(0) as u32,
        seq: lesson.seq.max(0) as u32,
        topic: scrub(topic),
        neighbours,
    };
    let pid = req.progress_id.map(|u| u.to_string());
    let r: LessonSuggestResult = call_job(
        &state,
        "/v1/tasks/lesson-suggest",
        &caller,
        pid.as_deref(),
        &task,
    )
    .await
    .map_err(gateway_error)?;
    let mut lesson = r.lesson;
    domain::plan::official::align_tags(&mut lesson.requirements, &task_podstawa);
    // The teacher's own words stay (the gateway saw the PII-scrubbed copy).
    lesson.topic = topic.to_string();
    Ok(Json(lesson))
}

/// Gateway failures as API errors (the studio uses the same codes on its jobs).
pub(crate) fn gateway_error(e: GatewayError) -> ApiError {
    let status = match e {
        GatewayError::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
        GatewayError::LicenceRejected => StatusCode::FORBIDDEN,
        GatewayError::Failed => StatusCode::BAD_GATEWAY,
        GatewayError::BudgetExceeded => StatusCode::TOO_MANY_REQUESTS,
        // Only studio quick changes produce it; listed for completeness.
        GatewayError::Unchanged => StatusCode::CONFLICT,
        // Phase 21: the own key's limit or credit - this quick suggestion is not queued, the
        // teacher tries again later (the message says when it may work).
        GatewayError::RateLimited(_) => StatusCode::TOO_MANY_REQUESTS,
        GatewayError::Quota { .. } => StatusCode::PAYMENT_REQUIRED,
        GatewayError::KeyRejected | GatewayError::KeyMissing | GatewayError::OwnKeysDisabled => {
            StatusCode::CONFLICT
        }
    };
    ApiError::new(status, e.code())
}

//! Task endpoints: each verifies the licence, runs the pipeline and logs usage.
//!
//! Phase 21 (2026-12-10): one runner for every task (`run`) - licence, the provider for this
//! request (the teacher's own key or the gateway's own, see `own`), live progress, budget, usage
//! log and errors. The endpoints only name the task and the pipeline step.

use crate::{Gateway, err, own, verify_licence};
use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use domain::adapt::report::{ReportResult, ReportTask};
use domain::adapt::version::{VersionResult, VersionTask};
use domain::generation::{
    LessonsResult, LessonsTask, OutlineResult, OutlineTask, RequirementsTask, Usage,
};
use domain::homework::grading::{GradeResult, GradeTask};
use domain::lesson_suggest::{LessonSuggestResult, LessonSuggestTask};
use domain::materials::{MaterialsResult, MaterialsTask};
use domain::studio::{
    DesignResult, DesignTask, ItemResult, ItemTask, MaterialResult, MaterialTask, QuestionsResult,
    QuestionsTask, ReviewResult, ReviewTask,
};
use llm::Provider;
use serde::Serialize;
use std::sync::Arc;

pub(crate) fn pipeline_err(e: pipeline::PipelineError) -> Response {
    // 2026-11-10 (kit rehearsal): a model that is still downloading or loading (unreachable, or
    // llama.cpp's 503 "Loading model") is temporary - the portal waits and tries again.
    if let pipeline::PipelineError::Llm(
        llm::LlmError::Http(_) | llm::LlmError::Send(_) | llm::LlmError::Status(503, _),
    ) = &e
    {
        tracing::warn!(error = %e, "model not available yet");
        return err(StatusCode::SERVICE_UNAVAILABLE, "model_unavailable");
    }
    // Phase 21: the own key's limit, credit or rejection - the portal pauses the job or tells
    // the teacher to check the key.
    if let pipeline::PipelineError::Llm(l) = &e
        && let Some(r) = own::provider_err(l)
    {
        tracing::warn!(error = %e, "provider limit or key");
        return r;
    }
    // Phase 20: a quick change the model would not make - the teacher gets a message of its own.
    if let pipeline::PipelineError::Unchanged = &e {
        tracing::warn!("studio change returned the proposal unchanged");
        return err(StatusCode::CONFLICT, "proposal_unchanged");
    }
    tracing::error!(error = %e, "generation failed");
    err(StatusCode::BAD_GATEWAY, "generation_failed")
}

/// Tokens a task used (for the budget and the usage log).
pub(crate) trait Used {
    /// The usage of the run.
    fn usage(&self) -> &Usage;
}

macro_rules! used {
    ($($t:ty),*) => { $(impl Used for $t { fn usage(&self) -> &Usage { &self.usage } })* };
}
used!(
    OutlineResult,
    LessonsResult,
    MaterialsResult,
    DesignResult,
    MaterialResult,
    ItemResult,
    ReviewResult,
    QuestionsResult,
    LessonSuggestResult,
    GradeResult,
    ReportResult,
    VersionResult
);

/// Run one task: licence, provider, budget (gateway model only), progress, usage log, answer.
pub(crate) async fn run<R, Fut>(
    g: &Gateway,
    headers: &HeaderMap,
    task: &'static str,
    step: impl FnOnce(Arc<Provider>) -> Fut,
) -> Response
where
    R: Serialize + Used,
    Fut: Future<Output = Result<R, pipeline::PipelineError>>,
{
    let lic = match verify_licence(g, headers) {
        Ok(l) => l,
        Err((st, code)) => return err(st, code),
    };
    let provider = match own::resolve(g, headers) {
        Ok(p) => p,
        Err(r) => return *r,
    };
    // Phase 21: the daily budget guards the gateway's own model; an own key is the teacher's.
    let gateway_model = Arc::ptr_eq(&provider, &g.provider);
    if gateway_model && !g.budget.allows(lic.licence_id, (g.today)()) {
        return err(StatusCode::TOO_MANY_REQUESTS, "budget_exceeded");
    }
    let name = provider.name();
    match crate::progress::track(g, headers, lic.licence_id, task, step(provider)).await {
        Ok(r) => {
            let u = r.usage();
            if gateway_model {
                g.budget.add(
                    lic.licence_id,
                    (g.today)(),
                    u.input_tokens + u.output_tokens,
                );
            }
            tracing::info!(school = %lic.school_id, task, provider = name,
                input = u.input_tokens, output = u.output_tokens, "usage");
            Json(r).into_response()
        }
        Err(e) => pipeline_err(e),
    }
}

pub(crate) async fn outline(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(task): Json<OutlineTask>,
) -> Response {
    run(&g, &headers, "outline", |p| async move {
        pipeline::run_outline(&p, &task).await
    })
    .await
}

pub(crate) async fn lessons(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(task): Json<LessonsTask>,
) -> Response {
    run(&g, &headers, "lessons", |p| async move {
        pipeline::run_lessons(&p, &task).await
    })
    .await
}

/// Phase 25 B6: the podstawa's requirements for a dział's lessons as they are.
pub(crate) async fn requirements(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(task): Json<RequirementsTask>,
) -> Response {
    run(&g, &headers, "requirements", |p| async move {
        pipeline::run_requirements(&p, &task).await
    })
    .await
}

pub(crate) async fn materials(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(task): Json<MaterialsTask>,
) -> Response {
    run(&g, &headers, "materials", |p| async move {
        pipeline::run_materials(&p, &task).await
    })
    .await
}

pub(crate) async fn studio_design(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(task): Json<DesignTask>,
) -> Response {
    run(&g, &headers, "studio_design", |p| async move {
        pipeline::studio::run_design(&p, &task).await
    })
    .await
}

pub(crate) async fn studio_material(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(task): Json<MaterialTask>,
) -> Response {
    run(&g, &headers, "studio_material", |p| async move {
        pipeline::studio::run_material(&p, &task).await
    })
    .await
}

pub(crate) async fn studio_item(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(task): Json<ItemTask>,
) -> Response {
    run(&g, &headers, "studio_item", |p| async move {
        pipeline::studio::run_item(&p, &task).await
    })
    .await
}

pub(crate) async fn studio_review(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(task): Json<ReviewTask>,
) -> Response {
    run(&g, &headers, "studio_review", |p| async move {
        pipeline::studio::run_review(&p, &task).await
    })
    .await
}

/// Phase 21: the questions before the first proposal.
pub(crate) async fn studio_questions(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(task): Json<QuestionsTask>,
) -> Response {
    run(&g, &headers, "studio_questions", |p| async move {
        pipeline::studio::run_questions(&p, &task).await
    })
    .await
}

/// Phase 23 Stage 2 (H5): the draft of a handed-in work's grade.
pub(crate) async fn homework_grade(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(task): Json<GradeTask>,
) -> Response {
    run(&g, &headers, "homework_grade", |p| async move {
        pipeline::homework::run_grade(&p, &task).await
    })
    .await
}

/// Phase 23 Stage 3 (A4): how one pupil learns, and suggested changes to the profile.
pub(crate) async fn pupil_report(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(task): Json<ReportTask>,
) -> Response {
    run(&g, &headers, "pupil_report", |p| async move {
        pipeline::pupil_report::run_report(&p, &task).await
    })
    .await
}

/// Phase 23 Stage 3 (A3): one material of a lesson reworked for one pupil.
pub(crate) async fn studio_version(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(task): Json<VersionTask>,
) -> Response {
    run(&g, &headers, "studio_version", |p| async move {
        pipeline::studio::run_version(&p, &task).await
    })
    .await
}

pub(crate) async fn lesson_suggest(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Json(task): Json<LessonSuggestTask>,
) -> Response {
    run(&g, &headers, "lesson_suggest", |p| async move {
        pipeline::run_lesson(&p, &task).await
    })
    .await
}

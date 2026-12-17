//! LLM gateway (runs on our EU host). Every request must carry a valid licence activation code
//! (`x-licence-code`) that covers today; the gateway builds the prompts, calls the provider and
//! returns validated JSON. Portals never hold prompts; since Phase 21 a portal may send the
//! teacher's or school's own Claude / OpenAI key with a task (`own`), stored encrypted there.

use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::NaiveDate;
use licence::{KeyRing, LicencePayload, decode_and_verify};
use llm::Provider;
use serde_json::json;
use std::sync::Arc;

pub mod budget;
mod chat;
pub mod kit;
pub mod own;
pub mod progress;
mod tasks;

use tasks::{
    homework_grade, lesson_suggest, lessons, materials, outline, requirements, studio_design,
    studio_item, studio_material, studio_questions, studio_review, studio_version,
};

/// Maximum request body.
pub const BODY_LIMIT: usize = 2 * 1024 * 1024;

/// Gateway state.
#[derive(Clone)]
pub struct Gateway {
    /// Licence public keys.
    pub keys: Arc<KeyRing>,
    /// LLM provider.
    pub provider: Arc<Provider>,
    /// Current date (injectable for tests).
    pub today: Arc<dyn Fn() -> NaiveDate + Send + Sync>,
    /// Per-licence daily token budget.
    pub budget: Arc<budget::Budget>,
    /// Laptop kit: shared models folder for download progress (Phase 15); None when hosted.
    pub models_dir: Option<std::path::PathBuf>,
    /// Live progress of running tasks (2026-11-10).
    pub progress: Arc<progress::Registry>,
    /// Phase 21: tasks may bring the teacher's or school's own Claude / OpenAI key
    /// (`ALLOW_OWN_KEYS`).
    pub own_keys: bool,
    /// Phase 21: providers built from own keys.
    pub own: Arc<own::Cache>,
    /// Phase 21: address used instead of Anthropic's / OpenAI's for own keys - tests only (a
    /// local mock provider); `None` in production.
    pub own_base: Option<String>,
}

pub(crate) fn err(status: StatusCode, code: &str) -> Response {
    (status, Json(json!({ "error": code }))).into_response()
}

/// Verify the licence header and the licence's daily budget; returns the payload of a code that
/// covers today.
pub fn authorize(
    g: &Gateway,
    headers: &HeaderMap,
) -> Result<LicencePayload, (StatusCode, &'static str)> {
    let p = verify_licence(g, headers)?;
    if !g.budget.allows(p.licence_id, (g.today)()) {
        return Err((StatusCode::TOO_MANY_REQUESTS, "budget_exceeded"));
    }
    Ok(p)
}

/// Verify the licence header only. Phase 21: tasks with the teacher's own key are paid by the
/// teacher, so the daily budget (which protects the gateway's own model) does not apply to them.
pub fn verify_licence(
    g: &Gateway,
    headers: &HeaderMap,
) -> Result<LicencePayload, (StatusCode, &'static str)> {
    let code = headers
        .get("x-licence-code")
        .and_then(|v| v.to_str().ok())
        .ok_or((StatusCode::UNAUTHORIZED, "licence_missing"))?;
    let p = decode_and_verify(code, &g.keys)
        .map_err(|_| (StatusCode::FORBIDDEN, "licence_rejected"))?;
    if !p.covers((g.today)()) {
        return Err((StatusCode::FORBIDDEN, "licence_rejected"));
    }
    Ok(p)
}

/// Provider and model readiness for the portal's status lights (Phase 15). No licence needed:
/// the gateway sits on the internal network and this reveals only the provider and model name.
async fn status(axum::extract::State(g): axum::extract::State<Gateway>) -> Json<serde_json::Value> {
    Json(json!({
        "provider": g.provider.name(),
        "model": g.provider.model_label(),
        "state": g.provider.state().await,
        "download": g.models_dir.as_deref().and_then(kit::download)
    }))
}

/// Build the router.
pub fn router(g: Gateway) -> Router {
    Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route("/status", get(status))
        .route("/v1/tasks/outline", post(outline))
        .route("/v1/tasks/lessons", post(lessons))
        .route("/v1/tasks/materials", post(materials))
        .route("/v1/tasks/studio-design", post(studio_design))
        .route("/v1/tasks/studio-material", post(studio_material))
        .route("/v1/tasks/studio-item", post(studio_item))
        .route("/v1/tasks/studio-review", post(studio_review))
        .route("/v1/tasks/studio-questions", post(studio_questions))
        .route("/v1/tasks/lesson-suggest", post(lesson_suggest))
        // Phase 25 B6: the requirements of a plan moved onto the new podstawa, also in the chat.
        .route("/v1/tasks/requirements", post(requirements))
        .route("/v1/prompts/requirements", post(chat::requirements_prompt))
        .route("/v1/paste/requirements", post(chat::requirements_paste))
        .route(
            "/v1/prompts/requirements-pack",
            post(chat::requirements_pack_prompt),
        )
        // Phase 23 Stage 2 (H5): the draft of a handed-in work's grade, also in the own chat.
        .route("/v1/tasks/homework-grade", post(homework_grade))
        .route("/v1/prompts/homework-grade", post(chat::grade_prompt))
        .route("/v1/paste/homework-grade", post(chat::grade_paste))
        .route("/v1/tasks/pupil-report", post(tasks::pupil_report))
        .route("/v1/prompts/pupil-report", post(chat::report_prompt))
        .route("/v1/paste/pupil-report", post(chat::report_paste))
        // Phase 23 Stage 3 (A3): a lesson's material for one pupil; in the chat several pupils'.
        .route("/v1/tasks/studio-version", post(studio_version))
        .route("/v1/paste/studio-version", post(chat::version_paste))
        .route(
            "/v1/prompts/studio-versions",
            post(chat::versions_pack_prompt),
        )
        .route(
            "/v1/prompts/homework-versions",
            post(chat::homework_versions_prompt),
        )
        // Phase 22: the teacher's own ChatGPT or Claude chat (`chat.rs`).
        .route("/v1/prompts/studio-design", post(chat::design_prompt))
        .route("/v1/paste/studio-design", post(chat::design_paste))
        .route("/v1/prompts/studio-material", post(chat::material_prompt))
        .route("/v1/paste/studio-material", post(chat::material_paste))
        .route("/v1/prompts/studio-item", post(chat::item_prompt))
        .route("/v1/paste/studio-item", post(chat::item_paste))
        .route("/v1/prompts/studio-review", post(chat::review_prompt))
        .route("/v1/paste/studio-review", post(chat::review_paste))
        .route("/v1/prompts/studio-questions", post(chat::questions_prompt))
        .route("/v1/paste/studio-questions", post(chat::questions_paste))
        .route("/v1/prompts/studio-pack", post(chat::pack_prompt))
        // Phase 22 (B5): the year plan in the teacher's own chat.
        .route("/v1/prompts/outline", post(chat::outline_prompt))
        .route("/v1/paste/outline", post(chat::outline_paste))
        .route("/v1/prompts/lessons", post(chat::lessons_prompt))
        .route("/v1/paste/lessons", post(chat::lessons_paste))
        .route("/v1/prompts/lessons-pack", post(chat::lessons_pack_prompt))
        .route("/v1/prompts/materials", post(chat::materials_prompt))
        .route("/v1/paste/materials", post(chat::materials_paste))
        .route(
            "/v1/prompts/materials-pack",
            post(chat::materials_pack_prompt),
        )
        .route("/v1/progress/{id}", get(progress::get))
        .route("/v1/ai/check", post(own::check))
        .layer(axum::extract::DefaultBodyLimit::max(BODY_LIMIT))
        .with_state(g)
}

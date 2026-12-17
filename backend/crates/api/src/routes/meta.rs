//! Health check and build version.

use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use serde_json::{Value, json};

/// Liveness probe for docker healthchecks.
pub async fn healthz() -> &'static str {
    "ok"
}

/// Version and build for the badge (from the runtime environment).
pub async fn version(State(state): State<AppState>) -> Json<Value> {
    Json(json!({ "version": state.config.version, "build": state.config.build }))
}

/// Demo logins for testing (empty unless `PORTAL_DEMO_ACCOUNTS` is set).
pub async fn demo(State(state): State<AppState>) -> Json<Value> {
    Json(json!({ "accounts": state.config.demo_accounts }))
}

/// Optional features the UI may show (compliance items CR-01..CR-04, all off by default;
/// Phase 22/23: `pupil_module`, `homework` (Stage 2), `adaptation` (Stage 3), and `pupil_base_url` - the pupils' address when it is not the
/// teacher's, as on the kit in a classroom).
pub async fn features(State(state): State<AppState>) -> Json<Value> {
    let c = &state.config;
    Json(
        json!({ "student_input": c.student_input, "multimedia": c.multimedia, "roster": c.roster, "grading": c.grading, "plan_tracking": c.plan_tracking, "pupil_module": c.pupil_module, "homework": c.homework, "adaptation": c.adaptation, "pupil_base_url": c.pupil_base_url }),
    )
}

/// Status lights of the laptop kit (Phase 15): database, AI gateway and the model behind it.
/// Public like `/api/version` - shown in the header before login; reveals no data. `kit` tells
/// the UI whether to show the lights at all (off on hosted portals).
pub async fn status(State(state): State<AppState>) -> Json<Value> {
    let db = db::pool::ping(&state.db).await;
    let url = format!("{}/status", state.config.gateway_url.trim_end_matches('/'));
    let gateway: Option<Value> = match state
        .http
        .get(url)
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
    {
        Ok(r) if r.status().is_success() => r.json().await.ok(),
        _ => None,
    };
    let model = gateway
        .as_ref()
        .map_or(json!("down"), |g| g["state"].clone());
    Json(json!({
        "kit": state.config.kit,
        // Phase 21: the assistant chosen at the kit's first start (`local` | `cloud`).
        "kit_ai": state.config.kit_ai,
        "db": db,
        "gateway": gateway.is_some(),
        "provider": gateway.as_ref().map(|g| g["provider"].clone()),
        "model": model,
        "model_name": gateway.as_ref().map(|g| g["model"].clone()),
        "download": gateway.as_ref().map(|g| g["download"].clone())
    }))
}

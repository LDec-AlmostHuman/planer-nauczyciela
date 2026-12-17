//! Live progress of a generation (2026-11-10, user: show that it works and the estimated time,
//! not a spinner). `GET /api/progress/{id}`: the gateway's snapshot of the running task with
//! that id - a plan or studio job, or a lesson suggestion the page started with its own id.
//! The gateway answers only for the school's own licence; the snapshot holds counts, no content.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use serde_json::Value;

/// The running task's snapshot, or `null` when it is not running (queued, finished, unknown).
pub async fn get(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<String>,
) -> ApiResult<Json<Option<Value>>> {
    let school_id = cu.school_id().ok_or(ApiError::FORBIDDEN)?;
    if id.is_empty() || id.len() > 64 || !id.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
        return Err(ApiError::bad("invalid_id"));
    }
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let code =
        db::licences::covering_code(&mut tx, school_id, &state.keys, (state.today)()).await?;
    tx.commit().await?;
    let Some(code) = code else {
        return Ok(Json(None));
    };
    let url = format!(
        "{}/v1/progress/{id}",
        state.config.gateway_url.trim_end_matches('/')
    );
    let res = state
        .http
        .get(url)
        .header("x-licence-code", code)
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await;
    Ok(Json(match res {
        Ok(r) if r.status().is_success() => r.json::<Value>().await.ok(),
        _ => None,
    }))
}

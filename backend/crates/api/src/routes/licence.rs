//! Licence status and activation (school admin). Available in locked mode.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::gate::{LicenceView, school_status};
use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use chrono::NaiveDate;
use licence::{LicenceError, LicenceKind, decode_and_verify};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

/// Installed licence without the code itself.
#[derive(Serialize)]
pub struct LicenceSummary {
    id: Uuid,
    kind: LicenceKind,
    valid_from: NaiveDate,
    valid_to: NaiveDate,
    max_teachers: u32,
    /// Phase 24 E: a school's licence or an individual teacher's.
    holder: licence::LicenceHolder,
}

/// Status plus installed licences.
#[derive(Serialize)]
pub struct LicenceResp {
    status: LicenceView,
    licences: Vec<LicenceSummary>,
}

/// Licence status of the user's school.
pub async fn status(
    State(state): State<AppState>,
    cu: CurrentUser,
) -> ApiResult<Json<LicenceResp>> {
    let school_id = cu.school_id().ok_or(ApiError::FORBIDDEN)?;
    let (status, list) = school_status(&state, school_id).await?;
    let licences = list
        .into_iter()
        .map(|p| LicenceSummary {
            id: p.licence_id,
            kind: p.kind,
            valid_from: p.valid_from,
            valid_to: p.valid_to,
            max_teachers: p.max_teachers,
            holder: p.holder,
        })
        .collect();
    Ok(Json(LicenceResp { status, licences }))
}

/// Activation request.
#[derive(Deserialize)]
pub struct InstallReq {
    code: String,
}

/// Install an activation code (school admin only).
pub async fn install(
    State(state): State<AppState>,
    cu: CurrentUser,
    Json(req): Json<InstallReq>,
) -> ApiResult<Json<LicenceResp>> {
    let school_id = cu.require_school_admin()?;
    let payload = decode_and_verify(&req.code, &state.keys).map_err(|e| match e {
        LicenceError::Malformed | LicenceError::BadPayload => ApiError::bad("licence_malformed"),
        _ => ApiError::bad("licence_invalid"),
    })?;
    if payload.school_id != school_id {
        return Err(ApiError::bad("licence_wrong_school"));
    }
    let code: String = req.code.split_whitespace().collect();
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let added = db::licences::install(&mut tx, &payload, &code, Some(cu.user.id)).await?;
    let detail = json!({ "licence_id": payload.licence_id, "new": added });
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "licence_installed",
        detail,
    )
    .await?;
    tx.commit().await?;
    status(State(state), cu).await
}

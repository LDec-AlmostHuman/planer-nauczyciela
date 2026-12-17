//! Calendar helpers for the class editor: pre-filled defaults and a live preview.

use crate::auth::CurrentUser;
use crate::error::ApiResult;
use axum::Json;
use calendar::defaults::DefaultsReq;
use calendar::{CalendarInput, Defaults, Schedule};

/// Suggested start/end and breaks for the selected school year and voivodeship.
pub async fn defaults(_cu: CurrentUser, Json(req): Json<DefaultsReq>) -> ApiResult<Json<Defaults>> {
    Ok(Json(calendar::defaults_for(&req)?))
}

/// Compute the schedule for unsaved input.
pub async fn preview(
    _cu: CurrentUser,
    Json(input): Json<CalendarInput>,
) -> ApiResult<Json<Schedule>> {
    Ok(Json(calendar::compute(&input)?))
}

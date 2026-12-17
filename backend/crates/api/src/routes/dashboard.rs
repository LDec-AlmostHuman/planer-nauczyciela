//! Dashboard: list of item titles. Stays available in locked mode (titles only).

use crate::auth::CurrentUser;
use crate::error::ApiResult;
use crate::routes::classes::visible;
use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use serde_json::{Value, json};

/// Titles of the classes the user can see (super admins see none).
pub async fn items(State(state): State<AppState>, cu: CurrentUser) -> ApiResult<Json<Value>> {
    if cu.school_id().is_none() {
        return Ok(Json(json!({ "items": [] })));
    }
    let items: Vec<Value> = visible(&state, &cu)
        .await?
        .iter()
        .map(|c| json!({ "id": c.id, "title": c.input.name, "subject": c.input.subject, "subject_name": c.input.subject_name, "school_year": c.input.school_year, "archived": c.archived, "school_name": c.input.school_name }))
        .collect();
    Ok(Json(json!({ "items": items })))
}

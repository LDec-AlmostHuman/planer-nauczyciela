//! Admin data exit: full JSON export of the school's data. Available in locked mode
//! (RODO art. 28(3)(g), EU Data Act) - school admin only.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::gate::school_status;
use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use axum::http::header::CONTENT_DISPOSITION;
use axum::response::{AppendHeaders, IntoResponse};
use chrono::Utc;
use serde_json::json;

/// Download everything stored for the admin's school.
pub async fn export(
    State(state): State<AppState>,
    cu: CurrentUser,
) -> ApiResult<impl IntoResponse> {
    let school_id = cu.require_school_admin()?;
    let (status, licences) = school_status(&state, school_id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let school = db::schools::get(&mut tx, school_id)
        .await?
        .ok_or(ApiError::INTERNAL)?;
    let users = db::users::list_for_school(&mut tx, school_id).await?;
    let audit = db::audit::export(&mut tx, school_id).await?;
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "data_exported",
        json!({}),
    )
    .await?;
    tx.commit().await?;
    let body = json!({
        "format": "planer-nauczyciela-export/1",
        "exported_at": Utc::now(),
        "school": school,
        "licence_status": status,
        "licences": licences,
        "users": users,
        "audit_log": audit,
        "programmes": [],
    });
    let name = format!(
        "attachment; filename=\"export-{}.json\"",
        Utc::now().format("%Y%m%d")
    );
    Ok((AppendHeaders([(CONTENT_DISPOSITION, name)]), Json(body)))
}

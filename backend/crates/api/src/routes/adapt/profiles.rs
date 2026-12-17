//! Step A1: "Potrzeby uczniów" - the zalecenia the teacher ticks per register number with a short
//! note (the user, 2026-12-12), and the pupil's own choices, which the teacher sees. Planer keeps
//! what to do, not the orzeczenie or a diagnosis. The class's own teacher only.

use super::guard;
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use db::adapt::profiles::{self, Profile};
use domain::adapt::profile::{Choices, clean_needs, clean_note};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

/// One number's profile as the teacher sees it.
#[derive(Serialize)]
pub struct ProfileView {
    /// Register number.
    pub number: i16,
    /// Zalecenia (codes).
    pub needs: Vec<String>,
    /// The teacher's note.
    pub note: String,
    /// The pupil's own "Jak chcesz się uczyć?", once chosen.
    pub choices: Option<Choices>,
}

impl From<Profile> for ProfileView {
    fn from(p: Profile) -> Self {
        Self {
            number: p.number,
            needs: p.needs,
            note: p.note,
            choices: p.choices,
        }
    }
}

async fn views(state: &AppState, school_id: Uuid, class_id: Uuid) -> ApiResult<Vec<ProfileView>> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let all = profiles::of_class(&mut tx, class_id).await?;
    tx.commit().await?;
    Ok(all.into_iter().map(ProfileView::from).collect())
}

/// `GET /api/classes/{id}/profiles` - every number of the class.
pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
) -> ApiResult<Json<Vec<ProfileView>>> {
    let school_id = guard(&state, &cu, class_id).await?;
    Ok(Json(views(&state, school_id, class_id).await?))
}

/// The zalecenia and the note of one number.
#[derive(Deserialize)]
pub struct NeedsReq {
    /// Ticked zalecenia (codes).
    #[serde(default)]
    pub needs: Vec<String>,
    /// Short note.
    #[serde(default)]
    pub note: String,
}

/// `PUT /api/classes/{id}/profiles/{number}`.
pub async fn save(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, number)): Path<(Uuid, i16)>,
    Json(req): Json<NeedsReq>,
) -> ApiResult<Json<Vec<ProfileView>>> {
    let school_id = guard(&state, &cu, class_id).await?;
    let needs = clean_needs(&req.needs).ok_or(ApiError::bad("invalid_needs"))?;
    let note = clean_note(&req.note).ok_or(ApiError::bad("invalid_needs_note"))?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    if !profiles::set_needs(&mut tx, class_id, number, &needs, &note).await? {
        return Err(ApiError::NOT_FOUND);
    }
    // The log says whose profile changed, not what is in it.
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "pupil_profile_saved",
        json!({ "class_id": class_id, "number": number }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(views(&state, school_id, class_id).await?))
}

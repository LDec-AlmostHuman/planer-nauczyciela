//! Phase 22 (C5, the pilot teacher's prototype: each plan topic is "Do przygotowania" or "Gotowa", the class
//! page counts "lekcje gotowe" and offers "Przygotuj kolejną lekcję"): which lessons of a year
//! plan the teacher has prepared in the studio, and whether each pack is ready - its final
//! documents built ("Generuj dokumenty końcowe") with every material still approved since.

use super::drafts::approved_pack;
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::{load_readable, school_of};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use serde::Serialize;
use std::collections::HashSet;
use uuid::Uuid;

/// A plan lesson's studio design (the newest one of the teacher's for that lesson).
#[derive(Serialize)]
pub struct LessonDesign {
    /// Plan lesson (the first hour of its topic, or the hour the design was made from).
    pub lesson_id: Uuid,
    /// Design to open ("Pakiet lekcji").
    pub design_id: Uuid,
    /// The pack is ready: final documents built and nothing un-approved or broken since.
    pub ready: bool,
    /// Phase 22 (D3): shared with the class in the pupils' module ("Udostępniona"); Phase 23
    /// Stage 1 sets it from the lessons shared (`db::pupils`).
    pub shared: bool,
}

/// The current teacher's designs on a year plan's lessons (designs are personal: another
/// teacher reading the class sees only their own).
pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<LessonDesign>>> {
    let school_id = school_of(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let p = db::programmes::get(&mut tx, id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    tx.commit().await?;
    load_readable(&state, &cu, p.class_id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (lesson_id, design_id) in db::studio::designs::of_programme(&mut tx, cu.user.id, id).await?
    {
        if !seen.insert(lesson_id) {
            continue;
        }
        let ready = match db::studio::designs::get(&mut tx, design_id).await? {
            Some(d) if d.final_at.is_some() => {
                let materials = db::studio::materials::list(&mut tx, design_id).await?;
                approved_pack(&d, materials)
                    .is_ok_and(|pack| pack.iter().all(|m| m.doc_error.is_none()))
            }
            _ => false,
        };
        let shared = db::pupils::shared(&mut tx, design_id).await?.is_some();
        out.push(LessonDesign {
            lesson_id,
            design_id,
            ready,
            shared,
        });
    }
    tx.commit().await?;
    Ok(Json(out))
}

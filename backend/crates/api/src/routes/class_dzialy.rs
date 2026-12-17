//! "Działy w tym roku" (Phase 25 B4, 2026-12-12; the user: "Yes, a 'Działy w tym roku' choice"):
//! the działy of the class's podstawa it covers this school year. The year plan, the
//! requirements map and the studio use only those (`api::podstawa::class_podstawa`); a lesson's
//! own tags may still come from any dział.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::podstawa::Target;
use crate::routes::class_access::{load_owned, load_readable, school_of};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use domain::ClassData;
use domain::plan::curriculum::Section;
use domain::plan::dzialy::{ChosenDzialy, top_level, valid};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The class's działy and the ones chosen for this year (empty: every dział).
#[derive(Serialize)]
pub struct Dzialy {
    /// The działy of the class's part of its podstawa, in the document's order; none when the
    /// podstawa has no headings or none is loaded.
    dzialy: Vec<Section>,
    /// Codes chosen for this school year.
    chosen: Vec<String>,
}

/// The teacher's choice; empty, or every dział: no narrowing.
#[derive(Deserialize)]
pub struct Choice {
    codes: Vec<String>,
}

async fn view(state: &AppState, cu: &CurrentUser, class: &ClassData) -> ApiResult<Dzialy> {
    let target = Target::from(class);
    let mut tx = db::tenant_tx(&state.db, school_of(cu)?).await?;
    let whole = Target {
        dzialy: &[],
        ..target
    };
    let (_, sections) = crate::podstawa::class_podstawa(&mut tx, &whole).await?;
    tx.commit().await?;
    let dzialy: Vec<Section> = top_level(&sections).into_iter().cloned().collect();
    let chosen = dzialy
        .iter()
        .filter(|d| target.dzialy.contains(&d.code))
        .map(|d| d.code.clone())
        .collect();
    Ok(Dzialy { dzialy, chosen })
}

/// The class's działy (any user who may read the class).
pub async fn get(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Dzialy>> {
    let class = load_readable(&state, &cu, id).await?;
    Ok(Json(view(&state, &cu, &class).await?))
}

/// Choose the działy for this year (the class's teacher). Codes must be działy of the class's
/// podstawa; none, or all of them, is stored as no choice.
pub async fn set(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
    Json(c): Json<Choice>,
) -> ApiResult<Json<Dzialy>> {
    let class = load_owned(&state, &cu, id).await?;
    if !valid(&c.codes) {
        return Err(ApiError::bad("invalid_dzialy"));
    }
    let current = view(&state, &cu, &class).await?;
    if c.codes
        .iter()
        .any(|code| !current.dzialy.iter().any(|d| &d.code == code))
    {
        return Err(ApiError::bad("invalid_dzialy"));
    }
    let chosen = (!c.codes.is_empty() && c.codes.len() < current.dzialy.len()).then(|| {
        ChosenDzialy {
            document: Target::from(&class).document_key(),
            // In the document's order.
            codes: current
                .dzialy
                .iter()
                .filter(|d| c.codes.contains(&d.code))
                .map(|d| d.code.clone())
                .collect(),
        }
    });
    let mut tx = db::tenant_tx(&state.db, school_of(&cu)?).await?;
    db::classes::set_dzialy(&mut tx, id, chosen.as_ref()).await?;
    tx.commit().await?;
    let class = ClassData {
        dzialy: chosen,
        ..class
    };
    Ok(Json(view(&state, &cu, &class).await?))
}

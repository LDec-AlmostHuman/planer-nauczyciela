//! Step A1, the pupil's side: "Jak chcesz się uczyć?" of a signed-in pupil is kept with their
//! number, so it follows them to another device, and the teacher sees it. Without signing in the
//! choice stays on the device, as in Stage 1.

use crate::auth::client_ip::ClientIp;
use crate::error::{ApiError, ApiResult};
use crate::routes::homework::pupil::pupil_of;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use db::homework::seats::Seat;
use domain::adapt::profile::Choices;

/// The page settings a signed-in pupil starts with: their own choice, else what the teacher's
/// zalecenia speak for; `None` - nothing to change (or the flag is off). The pupil's page never
/// gets the zalecenia themselves or the teacher's note.
pub async fn learn_of(state: &AppState, seat: &Seat) -> ApiResult<Option<Choices>> {
    if !state.config.adaptation {
        return Ok(None);
    }
    let mut tx = db::tenant_tx(&state.db, seat.school_id).await?;
    let p = db::adapt::profiles::of_seat(&mut tx, seat.id).await?;
    tx.commit().await?;
    Ok(p.and_then(|p| p.choices.or_else(|| Choices::from_needs(&p.needs))))
}

/// `PUT /api/public/class/{code}/pupil/learn`.
pub async fn save_learn(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Path(code): Path<String>,
    headers: HeaderMap,
    Json(choices): Json<Choices>,
) -> ApiResult<StatusCode> {
    let (_, seat) = pupil_of(&state, &ip, &code, &headers).await?;
    if !state.config.adaptation {
        return Err(ApiError::NOT_FOUND);
    }
    let mut tx = db::tenant_tx(&state.db, seat.school_id).await?;
    db::adapt::profiles::set_choices(&mut tx, seat.id, choices).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

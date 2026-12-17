//! Phase 23 Stage 2, step H2: the class's register numbers and PINs (the teacher's side). PINs
//! are shown once - when made or renewed - for the slips; Planer keeps only their hashes.

use crate::auth::{CurrentUser, password};
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::{load_owned, school_of};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use domain::homework::seat::{MAX_NUMBER, missing_numbers, valid_number};
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

/// Flag on and the class is the user's own.
async fn guard(state: &AppState, cu: &CurrentUser, class_id: Uuid) -> ApiResult<Uuid> {
    if !state.config.homework {
        return Err(ApiError::NOT_FOUND);
    }
    load_owned(state, cu, class_id).await?;
    school_of(cu)
}

/// A register number as the teacher sees it (no PIN - only its hash is kept).
#[derive(Serialize)]
pub struct SeatView {
    /// Register number.
    pub number: i16,
}

/// A number with its new PIN, for the slip.
#[derive(Serialize)]
pub struct Slip {
    /// Register number.
    pub number: i16,
    /// The PIN, shown this once.
    pub pin: String,
}

/// The numbers, and the slips of any new or renewed PINs.
#[derive(Serialize)]
pub struct SeatsResp {
    /// All numbers of the class.
    pub numbers: Vec<SeatView>,
    /// New PINs (empty when nothing was made).
    pub slips: Vec<Slip>,
}

fn new_pin() -> String {
    format!("{:04}", rand::rngs::OsRng.gen_range(0..10_000))
}

/// PINs for `numbers` with their hashes (Argon2, off the async threads).
async fn pins(numbers: Vec<i16>) -> ApiResult<Vec<(i16, String, String)>> {
    tokio::task::spawn_blocking(move || {
        numbers
            .into_iter()
            .map(|n| {
                let pin = new_pin();
                password::hash(&pin).map(|h| (n, pin, h))
            })
            .collect::<Option<Vec<_>>>()
    })
    .await
    .ok()
    .flatten()
    .ok_or(ApiError::INTERNAL)
}

async fn numbers(state: &AppState, school_id: Uuid, class_id: Uuid) -> ApiResult<Vec<SeatView>> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let seats = db::homework::seats::list(&mut tx, class_id).await?;
    tx.commit().await?;
    Ok(seats
        .into_iter()
        .map(|s| SeatView { number: s.number })
        .collect())
}

/// `GET /api/classes/{id}/seats`.
pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
) -> ApiResult<Json<SeatsResp>> {
    let school_id = guard(&state, &cu, class_id).await?;
    Ok(Json(SeatsResp {
        numbers: numbers(&state, school_id, class_id).await?,
        slips: Vec::new(),
    }))
}

/// "Liczba uczniów".
#[derive(Deserialize)]
pub struct CountReq {
    /// The class has numbers `1..=count` afterwards (existing ones keep their PINs).
    pub count: i16,
}

/// `POST /api/classes/{id}/seats` - numbers up to `count`, PINs for the new ones.
pub async fn create(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
    Json(req): Json<CountReq>,
) -> ApiResult<Json<SeatsResp>> {
    let school_id = guard(&state, &cu, class_id).await?;
    if !valid_number(req.count) {
        return Err(ApiError::bad("invalid_seat_count"));
    }
    let have: Vec<i16> = numbers(&state, school_id, class_id)
        .await?
        .into_iter()
        .map(|s| s.number)
        .collect();
    let made = pins(missing_numbers(&have, req.count)).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let mut slips = Vec::new();
    for (n, pin, hash) in made {
        if db::homework::seats::add(&mut tx, school_id, class_id, n, &hash).await? {
            slips.push(Slip { number: n, pin });
        }
    }
    let detail = json!({ "class_id": class_id, "added": slips.len() });
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "pupil_seats_added",
        detail,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(SeatsResp {
        numbers: numbers(&state, school_id, class_id).await?,
        slips,
    }))
}

/// "Nowy PIN" for some numbers, or for all when none are given.
#[derive(Deserialize)]
pub struct PinsReq {
    /// Numbers to renew; empty - every number of the class.
    #[serde(default)]
    pub numbers: Vec<i16>,
}

/// `POST /api/classes/{id}/seats/pins` - new PINs (the old ones and their sessions end).
pub async fn renew(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(class_id): Path<Uuid>,
    Json(req): Json<PinsReq>,
) -> ApiResult<Json<SeatsResp>> {
    let school_id = guard(&state, &cu, class_id).await?;
    let have: Vec<i16> = numbers(&state, school_id, class_id)
        .await?
        .into_iter()
        .map(|s| s.number)
        .collect();
    let wanted: Vec<i16> = if req.numbers.is_empty() {
        have
    } else if req.numbers.len() > MAX_NUMBER as usize
        || req.numbers.iter().any(|n| !have.contains(n))
    {
        return Err(ApiError::bad("unknown_seat"));
    } else {
        req.numbers
    };
    let made = pins(wanted).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let mut slips = Vec::new();
    for (n, pin, hash) in made {
        if db::homework::seats::set_pin(&mut tx, class_id, n, &hash).await? {
            slips.push(Slip { number: n, pin });
        }
    }
    let detail = json!({ "class_id": class_id, "renewed": slips.len() });
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "pupil_pins_renewed",
        detail,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(SeatsResp {
        numbers: numbers(&state, school_id, class_id).await?,
        slips,
    }))
}

/// `DELETE /api/classes/{id}/seats/{number}` - the number goes, with the pupil's work.
pub async fn delete(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((class_id, number)): Path<(Uuid, i16)>,
) -> ApiResult<Json<SeatsResp>> {
    let school_id = guard(&state, &cu, class_id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    if !db::homework::seats::delete(&mut tx, class_id, number).await? {
        return Err(ApiError::NOT_FOUND);
    }
    let detail = json!({ "class_id": class_id, "number": number });
    db::audit::record(
        &mut tx,
        Some(school_id),
        Some(cu.user.id),
        "pupil_seat_deleted",
        detail,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(SeatsResp {
        numbers: numbers(&state, school_id, class_id).await?,
        slips: Vec::new(),
    }))
}

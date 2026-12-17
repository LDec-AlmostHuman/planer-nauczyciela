//! Phase 23 Stage 2, step H2: a pupil signs in on the class's page with their register number and
//! PIN (the user, 2026-12-11: "Register no. + PIN"). The session names a seat of the class, never
//! a person, and lasts a school day. Wrong PINs are limited per IP and per number, so a 4-digit
//! PIN cannot be guessed online; an unknown number answers exactly like a wrong PIN.

use crate::auth::client_ip::ClientIp;
use crate::auth::{password, pupil_session, session};
use crate::error::{ApiError, ApiResult};
use crate::routes::adapt::pupil::learn_of;
use crate::routes::public_class::{class_of, limited};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::header::{COOKIE, SET_COOKIE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{AppendHeaders, IntoResponse, Response};
use chrono::{Duration, Utc};
use db::homework::seats::Seat;
use db::pupils::ClassCode;
use domain::adapt::profile::Choices;
use domain::homework::seat::{normalize_pin, valid_number};
use serde::{Deserialize, Serialize};

fn no_pupil() -> ApiError {
    ApiError::new(StatusCode::UNAUTHORIZED, "no_pupil")
}

fn token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(pupil_session::token_from_header)
}

/// The seat of the pupil signed in to this class; `None` - nobody is.
pub async fn seat_in(
    state: &AppState,
    class_id: uuid::Uuid,
    headers: &HeaderMap,
) -> ApiResult<Option<Seat>> {
    let Some(token) = token(headers) else {
        return Ok(None);
    };
    let mut tx = db::system_tx(&state.db).await?;
    let seat =
        db::homework::sessions::seat_of(&mut tx, &session::hash_token(token), Utc::now()).await?;
    tx.commit().await?;
    Ok(seat.filter(|s| s.class_id == class_id))
}

/// The class of the code and the signed-in pupil's seat in it (for every pupil's homework route).
pub async fn pupil_of(
    state: &AppState,
    ip: &str,
    code: &str,
    headers: &HeaderMap,
) -> ApiResult<(ClassCode, Seat)> {
    let c = class_of(state, ip, code).await?;
    if !state.config.homework {
        return Err(ApiError::NOT_FOUND);
    }
    let seat = seat_in(state, c.class_id, headers)
        .await?
        .ok_or_else(no_pupil)?;
    Ok((c, seat))
}

/// The signed-in pupil as the page shows them.
#[derive(Serialize)]
pub struct PupilView {
    /// Register number.
    pub number: i16,
    /// Phase 23 Stage 3 (A1): the page saves "Jak chcesz się uczyć?" to the number.
    pub adapts: bool,
    /// The settings to start with; `None` - keep the device's.
    pub learn: Option<Choices>,
}

async fn view(state: &AppState, seat: &Seat) -> ApiResult<PupilView> {
    Ok(PupilView {
        number: seat.number,
        adapts: state.config.adaptation,
        learn: learn_of(state, seat).await?,
    })
}

/// Number and PIN from the slip.
#[derive(Deserialize)]
pub struct SignIn {
    /// Register number.
    pub number: i16,
    /// The PIN as typed.
    pub pin: String,
}

/// `POST /api/public/class/{code}/pupil`.
pub async fn sign_in(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Path(code): Path<String>,
    Json(req): Json<SignIn>,
) -> ApiResult<Response> {
    let c = class_of(&state, &ip, &code).await?;
    if !state.config.homework {
        return Err(ApiError::NOT_FOUND);
    }
    let seat_key = format!("{}:{}", c.class_id, req.number);
    if state.limits.pupil_pins.blocked(&ip) || state.limits.seat_pins.blocked(&seat_key) {
        return Err(limited());
    }
    let seat = if valid_number(req.number) {
        let mut tx = db::system_tx(&state.db).await?;
        let s = db::homework::seats::by_number(&mut tx, c.class_id, req.number).await?;
        tx.commit().await?;
        s
    } else {
        None
    };
    let pin = normalize_pin(&req.pin).unwrap_or_default();
    let stored = seat
        .as_ref()
        .map_or(password::dummy_hash().to_string(), |s| s.pin_hash.clone());
    let ok = tokio::task::spawn_blocking(move || password::verify(&pin, &stored))
        .await
        .unwrap_or(false);
    let seat = match seat {
        Some(s) if ok => s,
        _ => {
            state.limits.pupil_pins.allow(&ip);
            state.limits.seat_pins.allow(&seat_key);
            return Err(ApiError::new(StatusCode::UNAUTHORIZED, "wrong_pin"));
        }
    };
    state.limits.seat_pins.reset(&seat_key);
    let (token, hash) = session::new_token();
    let mut tx = db::system_tx(&state.db).await?;
    let expires = Utc::now() + Duration::hours(pupil_session::HOURS);
    db::homework::sessions::start(&mut tx, &seat, &hash, expires).await?;
    tx.commit().await?;
    let cookie = pupil_session::set_cookie(&token, state.config.cookie_secure);
    Ok((
        AppendHeaders([(SET_COOKIE, cookie)]),
        Json(view(&state, &seat).await?),
    )
        .into_response())
}

/// `GET /api/public/class/{code}/pupil` - who is signed in (401 `no_pupil` when nobody).
pub async fn me(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Path(code): Path<String>,
    headers: HeaderMap,
) -> ApiResult<Json<PupilView>> {
    let (_, seat) = pupil_of(&state, &ip, &code, &headers).await?;
    Ok(Json(view(&state, &seat).await?))
}

/// `DELETE /api/public/class/{code}/pupil` - sign out.
pub async fn sign_out(
    State(state): State<AppState>,
    Path(_code): Path<String>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    if let Some(t) = token(&headers) {
        let mut tx = db::system_tx(&state.db).await?;
        db::homework::sessions::end(&mut tx, &session::hash_token(t)).await?;
        tx.commit().await?;
    }
    Ok((
        AppendHeaders([(SET_COOKIE, pupil_session::clear_cookie())]),
        StatusCode::NO_CONTENT,
    )
        .into_response())
}

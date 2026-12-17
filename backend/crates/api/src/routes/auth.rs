//! Login, logout, current user and password change.

use crate::auth::client_ip::ClientIp;
use crate::auth::{CurrentUser, password, session};
use crate::error::{ApiError, ApiResult};
use crate::gate::{LicenceView, school_status};
use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use axum::http::header::SET_COOKIE;
use axum::response::{AppendHeaders, IntoResponse};
use chrono::{Duration, Utc};
use domain::User;
use serde::{Deserialize, Serialize};
use serde_json::json;

/// Login request.
#[derive(Deserialize)]
pub struct LoginReq {
    email: String,
    password: String,
}

/// Current user with the school's licence status.
#[derive(Serialize)]
pub struct Me {
    user: User,
    school_name: Option<String>,
    licence: Option<LicenceView>,
}

/// Log in and set the session cookie.
pub async fn login(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Json(req): Json<LoginReq>,
) -> ApiResult<impl IntoResponse> {
    let email_key = req.email.trim().to_lowercase();
    if !state.limits.login_ip.allow(&ip) || !state.limits.login_email.allow(&email_key) {
        return Err(ApiError::new(
            axum::http::StatusCode::TOO_MANY_REQUESTS,
            "too_many_attempts",
        ));
    }
    let mut tx = db::system_tx(&state.db).await?;
    let found = db::users::find_for_login(&mut tx, req.email.trim()).await?;
    let user = match found {
        Some((user, hash)) if password::verify(&req.password, &hash) => {
            state.limits.login_email.reset(&email_key);
            user
        }
        found => {
            if found.is_none() {
                // Same Argon2 cost for unknown e-mails, so timing does not reveal accounts.
                password::verify(&req.password, password::dummy_hash());
            }
            return Err(ApiError::new(
                axum::http::StatusCode::UNAUTHORIZED,
                "bad_credentials",
            ));
        }
    };
    let (token, token_hash) = session::new_token();
    let hours = state.config.session_hours;
    db::sessions::create(
        &mut tx,
        &token_hash,
        user.id,
        Utc::now() + Duration::hours(hours),
    )
    .await?;
    db::audit::record(&mut tx, user.school_id, Some(user.id), "login", json!({})).await?;
    tx.commit().await?;
    let cookie = session::set_cookie(&token, hours * 3600, state.config.cookie_secure);
    Ok((
        AppendHeaders([(SET_COOKIE, cookie)]),
        Json(json!({ "ok": true })),
    ))
}

/// Log out and clear the cookie.
pub async fn logout(
    State(state): State<AppState>,
    cu: CurrentUser,
) -> ApiResult<impl IntoResponse> {
    let mut tx = db::system_tx(&state.db).await?;
    db::sessions::delete(&mut tx, &cu.token_hash).await?;
    tx.commit().await?;
    Ok((
        AppendHeaders([(SET_COOKIE, session::clear_cookie())]),
        Json(json!({ "ok": true })),
    ))
}

/// Current user, school and licence status.
pub async fn me(State(state): State<AppState>, cu: CurrentUser) -> ApiResult<Json<Me>> {
    let (school_name, licence) = match cu.school_id() {
        Some(id) => {
            let mut tx = db::system_tx(&state.db).await?;
            let school = db::schools::get(&mut tx, id).await?;
            tx.commit().await?;
            (
                school.map(|s| s.name),
                Some(school_status(&state, id).await?.0),
            )
        }
        None => (None, None),
    };
    Ok(Json(Me {
        user: cu.user,
        school_name,
        licence,
    }))
}

/// Phase 21: interface level request.
#[derive(Deserialize)]
pub struct UiLevelReq {
    level: String,
}

/// `PUT /api/auth/ui-level`: how much of the studio this user sees (header switch).
pub async fn set_ui_level(
    State(state): State<AppState>,
    cu: CurrentUser,
    Json(req): Json<UiLevelReq>,
) -> ApiResult<Json<serde_json::Value>> {
    if !domain::UI_LEVELS.contains(&req.level.as_str()) {
        return Err(ApiError::bad("invalid_ui_level"));
    }
    let mut tx = db::system_tx(&state.db).await?;
    db::users::set_ui_level(&mut tx, cu.user.id, &req.level).await?;
    tx.commit().await?;
    Ok(Json(json!({ "ui_level": req.level })))
}

/// Password change request.
#[derive(Deserialize)]
pub struct PasswordReq {
    current: String,
    new: String,
}

/// Change own password; other sessions of the user are ended.
pub async fn change_password(
    State(state): State<AppState>,
    cu: CurrentUser,
    Json(req): Json<PasswordReq>,
) -> ApiResult<Json<serde_json::Value>> {
    if req.new.chars().count() < password::MIN_LEN {
        return Err(ApiError::bad("password_too_short"));
    }
    let mut tx = db::system_tx(&state.db).await?;
    let (_, hash) = db::users::get_with_hash(&mut tx, cu.user.id)
        .await?
        .ok_or(ApiError::UNAUTHORIZED)?;
    if !password::verify(&req.current, &hash) {
        return Err(ApiError::bad("bad_current_password"));
    }
    let new_hash = password::hash(&req.new).ok_or(ApiError::INTERNAL)?;
    db::users::set_password(&mut tx, cu.user.id, &new_hash).await?;
    db::sessions::delete_others(&mut tx, cu.user.id, &cu.token_hash).await?;
    db::audit::record(
        &mut tx,
        cu.user.school_id,
        Some(cu.user.id),
        "password_changed",
        json!({}),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

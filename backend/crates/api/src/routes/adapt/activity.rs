//! Step A2: what a signed-in pupil does in a shared lesson - a part opened, the time on it, the
//! answer and the list of "Sprawdź, co potrafisz". The lesson page sends it every half a minute and
//! when the pupil leaves. Without signing in there is nobody to keep it for: 401, nothing written.

use crate::auth::client_ip::ClientIp;
use crate::error::{ApiError, ApiResult};
use crate::routes::homework::pupil::pupil_of;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use db::adapt::activity;
use serde::Deserialize;
use uuid::Uuid;

/// The lesson page's tab "Sprawdź, co potrafisz" (the frontend's `CHECK_TAB`).
pub const CHECK_PART: &str = "check";

/// The most time one report adds: the page reports every 30 s, so more is a sleeping computer or
/// a made-up number.
const REPORT_MAX_SECONDS: i32 = 120;

/// The longest "Czy potrafię...?" counted.
const ITEMS_MAX: i16 = 50;

/// One report of the page; each field only when it happened.
#[derive(Deserialize)]
pub struct Report {
    /// The part on screen (a kind of the lesson's material, or "check").
    #[serde(default)]
    pub part: Option<String>,
    /// It was opened just now.
    #[serde(default)]
    pub opened: bool,
    /// Time on it since the last report.
    #[serde(default)]
    pub seconds: i32,
    /// The question was answered: right or not.
    #[serde(default)]
    pub answered: Option<bool>,
    /// "Czy potrafię...?": ticked and all.
    #[serde(default)]
    pub ticked: Option<(i16, i16)>,
}

/// `POST /api/public/class/{code}/lessons/{id}/activity`.
pub async fn report(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Path((code, id)): Path<(String, Uuid)>,
    headers: HeaderMap,
    Json(req): Json<Report>,
) -> ApiResult<StatusCode> {
    let (class, seat) = pupil_of(&state, &ip, &code, &headers).await?;
    if !state.config.adaptation {
        return Err(ApiError::NOT_FOUND);
    }
    let mut tx = db::tenant_tx(&state.db, seat.school_id).await?;
    let lesson = db::pupils::shared(&mut tx, id)
        .await?
        .filter(|s| s.class_id == class.class_id)
        .ok_or(ApiError::NOT_FOUND)?;
    if let Some(part) = &req.part {
        let known = part == CHECK_PART
            || lesson
                .materials
                .as_array()
                .is_some_and(|m| m.iter().any(|m| m["kind"] == part.as_str()));
        if !known {
            return Err(ApiError::bad("unknown_part"));
        }
        let seconds = req.seconds.clamp(0, REPORT_MAX_SECONDS);
        if req.opened || seconds > 0 {
            let day = (state.today)();
            activity::add(&mut tx, seat.id, id, part, day, req.opened, seconds).await?;
        }
    }
    if let Some(right) = req.answered {
        activity::answered(&mut tx, seat.id, id, right).await?;
    }
    if let Some((ticked, items)) = req.ticked {
        let items = items.clamp(0, ITEMS_MAX);
        activity::ticked(&mut tx, seat.id, id, ticked.clamp(0, items), items).await?;
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

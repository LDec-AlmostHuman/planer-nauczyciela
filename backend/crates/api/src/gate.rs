//! Licence gate: computes a school's access state and blocks gated routes in locked mode.

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::Response;
use chrono::NaiveDate;
use licence::{
    AccessState, ClockCheck, LicenceHolder, LicencePayload, check_clock, compute_status, holder_of,
};
use serde::Serialize;
use uuid::Uuid;

/// Licence status as sent to the frontend.
#[derive(Debug, Clone, Serialize)]
pub struct LicenceView {
    /// Access state (`locked` also when the clock was tampered with).
    pub state: AccessState,
    /// Last day of continuous coverage.
    pub covered_until: Option<NaiveDate>,
    /// Days left (0 = last day).
    pub days_left: Option<i64>,
    /// First day of an already installed future licence.
    pub next_starts: Option<NaiveDate>,
    /// System clock moved backwards - admin must run `portalctl clock-reset`.
    pub clock_tampered: bool,
    /// Today as seen by the server.
    pub today: NaiveDate,
    /// Phase 24 E: a school's licence, or an individual teacher's.
    pub holder: LicenceHolder,
}

impl LicenceView {
    /// True when the full application may be used.
    pub fn has_access(&self) -> bool {
        !self.clock_tampered
            && matches!(
                self.state,
                AccessState::Active | AccessState::Warning | AccessState::FinalWarning
            )
    }
}

/// Load licences and evaluate the clock guard for one school.
pub async fn school_status(
    state: &AppState,
    school_id: Uuid,
) -> ApiResult<(LicenceView, Vec<LicencePayload>)> {
    let today = (state.today)();
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let licences = db::licences::load_verified(&mut tx, school_id, &state.keys).await?;
    let last_seen = db::state::clock_last_seen(&mut tx).await?;
    let clock_tampered = match check_clock(today, last_seen) {
        ClockCheck::Ok { last_seen: new } => {
            if Some(new) != last_seen {
                db::state::set(&mut tx, db::state::CLOCK_LAST_SEEN, &new.to_string()).await?;
            }
            false
        }
        ClockCheck::Tampered { .. } => true,
    };
    tx.commit().await?;
    let s = compute_status(&licences, today);
    let view = LicenceView {
        state: if clock_tampered {
            AccessState::Locked
        } else {
            s.state
        },
        covered_until: s.covered_until,
        days_left: s.days_left,
        next_starts: s.next_starts,
        clock_tampered,
        today,
        holder: holder_of(&licences, today),
    };
    Ok((view, licences))
}

/// Phase 24 E: who holds the school's licence (`licence::holder_of`), without the clock check.
pub async fn holder(state: &AppState, school_id: Uuid) -> ApiResult<LicenceHolder> {
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let licences = db::licences::load_verified(&mut tx, school_id, &state.keys).await?;
    tx.commit().await?;
    Ok(holder_of(&licences, (state.today)()))
}

/// Middleware for gated routes: 401 without session, 403 until a temporary password is
/// changed, 423 when the school is locked.
pub async fn require_access(
    State(state): State<AppState>,
    cu: CurrentUser,
    mut req: Request,
    next: Next,
) -> Result<Response, ApiError> {
    if cu.user.must_change_password {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "password_change_required",
        ));
    }
    if let Some(school_id) = cu.school_id() {
        let (view, _) = school_status(&state, school_id).await?;
        if !view.has_access() {
            return Err(ApiError::LOCKED);
        }
    }
    req.extensions_mut().insert(cu);
    Ok(next.run(req).await)
}

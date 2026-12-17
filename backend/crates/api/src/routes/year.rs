//! Route table of the year plan 2.0 (Phase 10).

use crate::routes::{curriculum, plan, plan_blocks, plan_moves, requirements};
use crate::state::AppState;
use axum::Router;
use axum::routing::{delete, get, post, put};

/// Phase 10 routes (licence-gated).
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/programmes/{id}/plan", get(plan::get))
        .route("/api/programmes/{id}/reserve", put(plan::set_reserve))
        .route(
            "/api/programmes/{id}/lost/{date}/{n}",
            delete(plan_moves::restore),
        )
        .route("/api/programmes/{id}/requirements", get(requirements::map))
        .route("/api/lessons/{id}/status", put(plan::set_status))
        .route("/api/lessons/{id}/postpone", post(plan_moves::postpone))
        .route("/api/lessons/{id}/repeat", post(plan_moves::repeat))
        // Phase 22 (C3): join a lesson to the topic before, or split it off.
        .route("/api/lessons/{id}/cont", put(plan_blocks::set_cont))
        .route("/api/curriculum/updates", get(curriculum::updates))
        .route(
            "/api/curriculum/updates/{id}/approve",
            post(curriculum::approve),
        )
        .route(
            "/api/curriculum/updates/{id}/dismiss",
            post(curriculum::dismiss),
        )
        .route(
            "/api/curriculum/{subject}/{school_type}",
            get(curriculum::current),
        )
}

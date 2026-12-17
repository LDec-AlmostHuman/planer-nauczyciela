//! Phase 23 Stage 3: adapting lessons to each pupil (`FEATURE_ADAPTATION`, together with
//! homework - the pupils' register numbers and PINs come from there).

pub mod activity;
pub mod homework_versions;
pub mod homework_versions_chat;
pub mod profiles;
pub mod pupil;
pub mod report;
pub mod report_ai;
pub mod versions;
pub mod versions_chat;

use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::{load_owned, school_of};
use crate::state::AppState;
use axum::Router;
use axum::routing::{get, post, put};
use uuid::Uuid;

/// The teacher's routes (signed in, licensed).
pub fn teacher_routes() -> Router<AppState> {
    Router::new()
        .route("/api/classes/{id}/profiles", get(profiles::list))
        .route("/api/classes/{id}/profiles/{number}", put(profiles::save))
        .route(
            "/api/classes/{id}/profiles/{number}/report",
            get(report::get),
        )
        .route(
            "/api/classes/{id}/profiles/{number}/report/suggestions",
            post(report::answer),
        )
        .route(
            "/api/classes/{id}/profiles/{number}/report/draft",
            post(report_ai::draft),
        )
        .route(
            "/api/classes/{id}/profiles/{number}/report/prompt",
            get(report_ai::prompt),
        )
        .route(
            "/api/classes/{id}/profiles/{number}/report/paste",
            post(report_ai::paste),
        )
        .route(
            "/api/classes/{id}/homework/{hid}/versions",
            get(homework_versions::list).post(homework_versions::prepare),
        )
        .route(
            "/api/classes/{id}/homework/{hid}/versions/approve",
            post(homework_versions::approve),
        )
        .route(
            "/api/classes/{id}/homework/{hid}/versions/chat",
            get(homework_versions_chat::prompt).post(homework_versions_chat::paste),
        )
        .route(
            "/api/classes/{id}/homework/{hid}/versions/{number}",
            get(homework_versions::one).put(homework_versions::correct),
        )
        .route(
            "/api/studio/designs/{id}/versions",
            get(versions::list).post(versions::prepare),
        )
        .route(
            "/api/studio/designs/{id}/versions/approve",
            post(versions::approve),
        )
        .route(
            "/api/studio/designs/{id}/versions/chat",
            get(versions_chat::prompt).post(versions_chat::paste),
        )
        .route(
            "/api/studio/designs/{id}/versions/{number}",
            get(versions::one),
        )
}

/// What a signed-in pupil's page calls (class code and the pupil's session; also on the kit's
/// pupils-only port).
pub fn pupil_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/public/class/{code}/pupil/learn",
            put(pupil::save_learn),
        )
        .route(
            "/api/public/class/{code}/lessons/{id}/activity",
            post(activity::report),
        )
}

/// Flag on and the class is the user's own; returns the school.
pub(crate) async fn guard(state: &AppState, cu: &CurrentUser, class_id: Uuid) -> ApiResult<Uuid> {
    if !state.config.adaptation {
        return Err(ApiError::NOT_FOUND);
    }
    load_owned(state, cu, class_id).await?;
    school_of(cu)
}

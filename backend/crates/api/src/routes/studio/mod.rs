//! Lesson studio API (Phase 08): designs, proposal flow, materials, source library, exports;
//! Phase 09: locks, single items, history, impacts, checks and review.

pub(crate) mod access;
mod answers;
pub(crate) mod chat;
mod checks;
mod designs;
mod doc_check;
mod drafts;
// Phase 23 Stage 2: homework from a ready pack takes the same approved materials.
pub(crate) use drafts::approved_pack;
mod exports;
pub(crate) mod extract;
mod flow;
mod from_lesson;
mod history;
mod impacts;
mod locks;
mod materials;
mod plan_status;
mod profile;
mod queue;
mod round_routes;
mod round_summary;
mod rounds;
// Phase 23 Stage 1: lessons shared with the class (`routes::pupils` reads `pupil_pack`).
pub(crate) mod share;

pub use rounds::{MAX_ANSWERS, PREFERENCES};
mod source_input;
mod sources;
mod validate;

use crate::state::AppState;
use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::{get, post, put};

/// Upload limit of the source route (file plus multipart overhead).
const UPLOAD_LIMIT: usize = extract::FILE_BYTES + 64 * 1024;

/// Studio routes (licence-gated).
pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/studio/designs",
            get(designs::list).post(designs::create),
        )
        .route(
            "/api/studio/designs/{id}",
            get(designs::get).delete(designs::delete),
        )
        .route("/api/studio/designs/{id}/tweak", post(flow::tweak))
        .route("/api/studio/designs/{id}/retry", post(flow::retry))
        .route("/api/studio/designs/{id}/answers", post(answers::answer))
        .route("/api/studio/designs/{id}/choose", post(flow::choose))
        .route("/api/studio/designs/{id}/proposal", put(flow::update))
        .route("/api/studio/designs/{id}/approve", post(flow::approve))
        // Phase 27: only what is missing after a failure; take back what waits.
        .route("/api/studio/designs/{id}/missing", post(queue::missing))
        .route("/api/studio/designs/{id}/stop", post(queue::stop))
        // Phase 22: the teacher's own ChatGPT or Claude chat (`chat.rs`).
        .route(
            "/api/studio/designs/{id}/chat",
            get(chat::prompt).post(chat::paste),
        )
        .route("/api/studio/designs/{id}/chat/mode", post(chat::mode))
        .route(
            "/api/studio/designs/{id}/materials/{kind}",
            put(materials::update),
        )
        .route(
            "/api/studio/designs/{id}/materials/{kind}/regenerate",
            post(materials::regenerate),
        )
        .route(
            "/api/studio/designs/{id}/export/{name}",
            get(exports::download),
        )
        .route(
            "/api/studio/from-lesson/{lesson_id}",
            post(from_lesson::from_lesson),
        )
        // Phase 22 (C5): the plan's lessons prepared in the studio, ready or not.
        .route("/api/programmes/{id}/studio", get(plan_status::list))
        .route(
            "/api/studio/sources",
            get(sources::list)
                .post(sources::create)
                .layer(DefaultBodyLimit::max(UPLOAD_LIMIT)),
        )
        .route(
            "/api/studio/sources/{id}",
            axum::routing::delete(sources::delete),
        )
        .route("/api/studio/sources/{id}/video", put(sources::set_video))
        .route("/api/classes/{id}/profile", put(profile::set_profile))
        .merge(consistency())
}

/// Phase 09 routes.
fn consistency() -> Router<AppState> {
    let d = "/api/studio/designs/{id}";
    let m = "/api/studio/designs/{id}/materials/{kind}";
    Router::new()
        .route(&format!("{m}/lock"), put(locks::lock))
        .route(&format!("{m}/item-lock"), put(locks::item_lock))
        .route(
            &format!("{m}/item-regenerate"),
            post(locks::item_regenerate),
        )
        .route(&format!("{m}/versions"), get(history::list))
        .route(
            &format!("{m}/versions/{{vid}}/restore"),
            post(history::restore),
        )
        .route(&format!("{m}/undo"), post(history::undo))
        // Phase 21: drafts, the final documents and the package.
        .route(&format!("{m}/approved"), put(drafts::approve))
        .route(&format!("{d}/final"), post(drafts::finalize))
        .route(&format!("{d}/package.zip"), get(drafts::package))
        // Phase 23 Stage 1: "Udostępnij uczniom", "Zaktualizuj", "Cofnij udostępnienie".
        .route(
            &format!("{d}/share"),
            get(share::get).post(share::share).delete(share::unshare),
        )
        .route(
            &format!("{d}/proposal/versions"),
            get(history::proposal_list),
        )
        .route(
            &format!("{d}/proposal/versions/{{vid}}/restore"),
            post(history::proposal_restore),
        )
        .route(&format!("{d}/impact-preview"), post(impacts::preview))
        .route(
            &format!("{d}/impacts/{{impact_id}}/dismiss"),
            post(impacts::dismiss),
        )
        .route(
            &format!("{d}/impacts/{{impact_id}}/fix"),
            post(impacts::fix),
        )
        .route(&format!("{d}/checks"), get(checks::checks))
        .route(&format!("{d}/review"), post(checks::review))
        .route(&format!("{d}/round"), put(round_routes::update))
        .route(&format!("{d}/round/close"), post(round_routes::close))
        .route(
            &format!("{d}/round/responses/{{rid}}"),
            put(round_routes::hide),
        )
        .route(&format!("{d}/round/qr.svg"), get(round_routes::qr))
        .route(&format!("{d}/round/propose"), post(round_routes::propose))
}

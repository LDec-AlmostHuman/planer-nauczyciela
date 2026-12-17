//! HTTP API (axum). Routes are split per resource; the licence gate sits in front of every
//! route that changes data or shows content, so locked mode leaves only the dashboard titles,
//! licence activation and the admin data exit.

pub mod ai;
pub mod auth;
pub mod error;
pub mod gate;
pub mod generation;
pub mod input_errors;
pub mod podstawa;
pub mod ratelimit;
pub mod routes;
pub mod rozklad;
pub mod rozklad_files;
pub mod state;

/// Phase 23 (S10): what pupils get from a final pack - for the demo seed (`portalctl`).
pub use routes::studio::share::pupil_view;
pub use state::{AppConfig, AppState, DemoAccount, Limits};

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::{HeaderName, HeaderValue};
use axum::middleware::from_fn_with_state;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::set_header::SetResponseHeaderLayer;

/// Maximum request body (JSON) size.
pub const BODY_LIMIT: usize = 1024 * 1024;

fn header(name: &'static str, value: &'static str) -> SetResponseHeaderLayer<HeaderValue> {
    SetResponseHeaderLayer::if_not_present(
        HeaderName::from_static(name),
        HeaderValue::from_static(value),
    )
}

/// Build the full application router.
pub fn router(state: AppState) -> Router {
    let gated = routes::gated().layer(from_fn_with_state(state.clone(), gate::require_access));
    secure(Router::new().merge(routes::open()).merge(gated), state)
}

/// Phase 23 Stage 1 (the kit in a classroom): the pupils' pages only - the app's files and the
/// pupils' API of a class code (`routes::pupils_public`), nothing of the teacher's: no login, no
/// session, no data. The kit serves it on its own port in the class's network
/// (`PUPIL_LISTEN`), while the teacher's portal stays on the laptop.
pub fn pupil_router(state: AppState) -> Router {
    // Every other API path is "not found" here (not the app's index.html).
    let rest = axum::routing::any(|| async { error::ApiError::NOT_FOUND });
    secure(routes::pupils_public().route("/api/{*rest}", rest), state)
}

/// The app's files behind the routes (the SPA falls back to `index.html`), the body limit and
/// the security headers - the same for both routers.
fn secure(routes: Router<AppState>, state: AppState) -> Router {
    let static_dir = state.config.static_dir.clone();
    let spa =
        ServeDir::new(&static_dir).fallback(ServeFile::new(format!("{static_dir}/index.html")));
    routes
        .fallback_service(spa)
        // Phase 20: unreadable bodies as {"error":"invalid_input","field":...}, not plain text.
        .layer(axum::middleware::map_response(
            input_errors::json_rejections,
        ))
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .layer(header("x-frame-options", "DENY"))
        .layer(header("x-content-type-options", "nosniff"))
        .layer(header("referrer-policy", "same-origin"))
        .layer(header(
            "permissions-policy",
            "camera=(), microphone=(), geolocation=()",
        ))
        .with_state(state)
}

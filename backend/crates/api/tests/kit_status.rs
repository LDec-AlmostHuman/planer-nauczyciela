//! Laptop kit status lights (Phase 15): `/api/meta/status` reports the database, the gateway and
//! the model behind it, without a login.

mod common;

use axum::http::StatusCode;
use common::{d, env};

#[tokio::test]
async fn test_status_reports_db_gateway_and_model_without_login() {
    let e = env(d(2026, 11, 5)).await;
    let (st, v, _) = e.call("GET", "/api/meta/status", None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["db"], true);
    assert_eq!(v["gateway"], true);
    assert_eq!(v["provider"], "mock");
    assert_eq!(v["model"], "ready");
    // Hosted portals do not show the lights; only the kit sets KIT_MODE=true.
    assert_eq!(v["kit"], false);
}

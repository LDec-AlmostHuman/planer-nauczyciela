//! End-to-end licence flow through the HTTP API.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use serde_json::json;

#[tokio::test]
async fn test_new_school_is_locked_until_licence_installed() {
    let e = env(d(2026, 10, 1)).await;
    let (school, pw) = e.school("Technikum 1", "admin@t1.pl").await;
    let admin = e.login("admin@t1.pl", &pw).await;

    let (st, me, _) = e.call("GET", "/api/auth/me", Some(&admin), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(me["licence"]["state"], "not_installed");
    let (st, body, _) = e.call("GET", "/api/admin/users", Some(&admin), None).await;
    assert_eq!(st, StatusCode::LOCKED);
    assert_eq!(body["error"], "licence_locked");

    let code = e.code(school, d(2026, 9, 1), d(2027, 6, 25), 5);
    let (st, body, _) = e
        .call(
            "POST",
            "/api/licence",
            Some(&admin),
            Some(json!({ "code": code })),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["status"]["state"], "active");
    let (st, _, _) = e.call("GET", "/api/admin/users", Some(&admin), None).await;
    assert_eq!(st, StatusCode::OK);
}

#[tokio::test]
async fn test_licence_for_other_school_is_rejected() {
    let e = env(d(2026, 10, 1)).await;
    let (_, pw) = e.school("Technikum 1", "admin@t1.pl").await;
    let (other, _) = e.school("Liceum 2", "admin@l2.pl").await;
    let admin = e.login("admin@t1.pl", &pw).await;
    let code = e.code(other, d(2026, 9, 1), d(2027, 6, 25), 0);
    let (st, body, _) = e
        .call(
            "POST",
            "/api/licence",
            Some(&admin),
            Some(json!({ "code": code })),
        )
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "licence_wrong_school");
}

#[tokio::test]
async fn test_warnings_then_locked_mode_keeps_dashboard_and_admin_export() {
    let e = env(d(2027, 6, 12)).await;
    let (school, pw) = e.school("Technikum 1", "admin@t1.pl").await;
    let admin = e.login("admin@t1.pl", &pw).await;
    let code = e.code(school, d(2026, 9, 1), d(2027, 6, 25), 0);
    e.call(
        "POST",
        "/api/licence",
        Some(&admin),
        Some(json!({ "code": code })),
    )
    .await;

    let (_, me, _) = e.call("GET", "/api/auth/me", Some(&admin), None).await;
    assert_eq!(me["licence"]["state"], "warning");
    *e.today.lock().unwrap() = d(2027, 6, 23);
    let (_, me, _) = e.call("GET", "/api/auth/me", Some(&admin), None).await;
    assert_eq!(me["licence"]["state"], "final_warning");

    *e.today.lock().unwrap() = d(2027, 6, 26);
    let (st, _, _) = e.call("GET", "/api/admin/users", Some(&admin), None).await;
    assert_eq!(st, StatusCode::LOCKED);
    let (st, _, _) = e.call("GET", "/api/dashboard", Some(&admin), None).await;
    assert_eq!(st, StatusCode::OK);
    let (st, body, _) = e.call("GET", "/api/admin/export", Some(&admin), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["format"], "planer-nauczyciela-export/1");

    let next = e.code(school, d(2027, 9, 1), d(2028, 6, 23), 0);
    e.call(
        "POST",
        "/api/licence",
        Some(&admin),
        Some(json!({ "code": next })),
    )
    .await;
    *e.today.lock().unwrap() = d(2027, 9, 1);
    let (st, _, _) = e.call("GET", "/api/admin/users", Some(&admin), None).await;
    assert_eq!(st, StatusCode::OK, "new code restores access");
}

#[tokio::test]
async fn test_clock_moved_back_locks_school() {
    let e = env(d(2026, 12, 1)).await;
    let (school, pw) = e.school("Technikum 1", "admin@t1.pl").await;
    let admin = e.login("admin@t1.pl", &pw).await;
    let code = e.code(school, d(2026, 9, 1), d(2027, 6, 25), 0);
    e.call(
        "POST",
        "/api/licence",
        Some(&admin),
        Some(json!({ "code": code })),
    )
    .await;
    *e.today.lock().unwrap() = d(2026, 11, 1);
    let (_, me, _) = e.call("GET", "/api/auth/me", Some(&admin), None).await;
    assert_eq!(me["licence"]["clock_tampered"], true);
    let (st, _, _) = e.call("GET", "/api/admin/users", Some(&admin), None).await;
    assert_eq!(st, StatusCode::LOCKED);
}

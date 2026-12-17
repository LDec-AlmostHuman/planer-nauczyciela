//! Accounts, roles, teacher limit and row-level security.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use serde_json::json;

#[tokio::test]
async fn test_admin_creates_teacher_who_cannot_use_admin_routes() {
    let e = env(d(2026, 10, 1)).await;
    let (school, pw) = e.school("Technikum 1", "admin@t1.pl").await;
    let admin = e.login("admin@t1.pl", &pw).await;
    let code = e.code(school, d(2026, 9, 1), d(2027, 6, 25), 1);
    e.call(
        "POST",
        "/api/licence",
        Some(&admin),
        Some(json!({ "code": code })),
    )
    .await;

    let req = json!({ "email": "Nauczyciel@T1.pl", "full_name": "Anna Nowak", "role": "teacher" });
    let (st, body, _) = e
        .call("POST", "/api/admin/users", Some(&admin), Some(req))
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["user"]["email"], "nauczyciel@t1.pl");
    let temp = body["temporary_password"].as_str().unwrap().to_string();

    let teacher = e.login("nauczyciel@t1.pl", &temp).await;
    let (_, me, _) = e.call("GET", "/api/auth/me", Some(&teacher), None).await;
    assert_eq!(me["user"]["must_change_password"], true);
    let (st, _, _) = e
        .call("GET", "/api/admin/users", Some(&teacher), None)
        .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _, _) = e
        .call("GET", "/api/admin/export", Some(&teacher), None)
        .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    let (st, body, _) = e.call("GET", "/api/classes", Some(&teacher), None).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert_eq!(body["error"], "password_change_required");

    let pw_req = json!({ "current": temp, "new": "nowe-haslo-123" });
    let (st, _, _) = e
        .call("POST", "/api/auth/password", Some(&teacher), Some(pw_req))
        .await;
    assert_eq!(st, StatusCode::OK);
    e.login("nauczyciel@t1.pl", "nowe-haslo-123").await;

    let second = json!({ "email": "drugi@t1.pl", "full_name": "Jan Kowalski", "role": "teacher" });
    let (st, body, _) = e
        .call("POST", "/api/admin/users", Some(&admin), Some(second))
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "teacher_limit_reached");
}

#[tokio::test]
async fn test_bad_credentials_and_missing_session() {
    let e = env(d(2026, 10, 1)).await;
    e.school("Technikum 1", "admin@t1.pl").await;
    let body = json!({ "email": "admin@t1.pl", "password": "wrong" });
    let (st, b, _) = e.call("POST", "/api/auth/login", None, Some(body)).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    assert_eq!(b["error"], "bad_credentials");
    let (st, _, _) = e.call("GET", "/api/auth/me", None, None).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_row_level_security_hides_other_schools() {
    let e = env(d(2026, 10, 1)).await;
    let (a, _) = e.school("Technikum 1", "admin@t1.pl").await;
    e.school("Liceum 2", "admin@l2.pl").await;
    let mut tx = db::tenant_tx(&e.app, a).await.unwrap();
    let visible: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(visible, 1, "tenant transaction sees only its own school");
    tx.commit().await.unwrap();
    let mut conn = e.app.acquire().await.unwrap();
    let none: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&mut *conn)
        .await
        .unwrap();
    assert_eq!(none, 0, "without a tenant scope nothing is visible");
}

//! Public API v1 with school API keys, login rate limiting and security headers.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use common::{d, env};
use domain::Role;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn get(
    e: &common::Env,
    uri: &str,
    bearer: Option<&str>,
) -> (StatusCode, Value, axum::http::HeaderMap) {
    let mut b = Request::builder().uri(uri);
    if let Some(k) = bearer {
        b = b.header(header::AUTHORIZATION, format!("Bearer {k}"));
    }
    let res = e
        .router
        .clone()
        .oneshot(b.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let (st, h) = (res.status(), res.headers().clone());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        st,
        serde_json::from_slice(&bytes)
            .unwrap_or(Value::String(String::from_utf8_lossy(&bytes).into())),
        h,
    )
}

#[tokio::test]
async fn test_api_key_lifecycle_and_scoping() {
    let e = env(d(2026, 10, 1)).await;
    let (school, pw) = e.school("Technikum 1", "admin@t1.pl").await;
    let admin = e.login("admin@t1.pl", &pw).await;
    e.licence(school, &admin).await;
    let teacher = e
        .login(
            "anna@t1.pl",
            &e.user(school, "anna@t1.pl", Role::Teacher).await,
        )
        .await;
    let (st, _, _) = e
        .call(
            "POST",
            "/api/admin/api-keys",
            Some(&teacher),
            Some(json!({ "name": "x" })),
        )
        .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (_, err, _) = e
        .call(
            "POST",
            "/api/admin/api-keys",
            Some(&admin),
            Some(json!({ "name": " " })),
        )
        .await;
    assert_eq!(err["error"], "invalid_key_name");
    let (st, created, _) = e
        .call(
            "POST",
            "/api/admin/api-keys",
            Some(&admin),
            Some(json!({ "name": "Librus" })),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let secret = created["secret"].as_str().unwrap().to_string();
    assert!(secret.starts_with("sk_") && created["key"]["prefix"].as_str().unwrap().len() == 9);

    let req = json!({ "school_year": "2026/2027", "voivodeship": "slaskie", "cohort": "sep", "graduating": false });
    let (_, def, _) = e
        .call("POST", "/api/calendar/defaults", Some(&teacher), Some(req))
        .await;
    let body = json!({ "name": "1TR", "subject": "marketing_reklama", "school_type": "technikum", "study_form": "dzienna",
        "grade": 1, "voivodeship": "slaskie", "school_year": "2026/2027", "cohort": "sep", "graduating": false,
        "calendar": { "start": def["start"], "end": "2026-10-30", "breaks": [], "pattern": { "type": "weekly", "per_weekday": [1, 0, 0, 0, 0, 0, 0] } } });
    let (_, class, _) = e
        .call("POST", "/api/classes", Some(&teacher), Some(body))
        .await;
    let cid = class["id"].as_str().unwrap();

    let (st, list, _) = get(&e, "/api/v1/classes", Some(&secret)).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(list[0]["name"], "1TR");
    let (_, detail, _) = get(&e, &format!("/api/v1/classes/{cid}"), Some(&secret)).await;
    assert_eq!(detail["total_lessons"], 8, "Mondays 7.09-26.10");
    let (_, lessons, _) = get(&e, &format!("/api/v1/classes/{cid}/lessons"), Some(&secret)).await;
    assert_eq!(lessons, json!([]));
    let (st, _, _) = get(&e, &format!("/api/v1/classes?key={secret}"), None).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED, "query key only on .ics");
    let (st, _, _) = get(&e, "/api/v1/classes", Some("sk_wrong")).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);

    let (other, opw) = e.school("Liceum 2", "admin@l2.pl").await;
    let oadmin = e.login("admin@l2.pl", &opw).await;
    e.licence(other, &oadmin).await;
    let (_, okey, _) = e
        .call(
            "POST",
            "/api/admin/api-keys",
            Some(&oadmin),
            Some(json!({ "name": "inny" })),
        )
        .await;
    let (st, _, _) = get(
        &e,
        &format!("/api/v1/classes/{cid}"),
        okey["secret"].as_str(),
    )
    .await;
    assert_eq!(
        st,
        StatusCode::NOT_FOUND,
        "other school's key cannot see the class"
    );

    *e.today.lock().unwrap() = d(2027, 6, 26);
    let (st, _, _) = get(&e, "/api/v1/classes", Some(&secret)).await;
    assert_eq!(st, StatusCode::LOCKED);
    *e.today.lock().unwrap() = d(2026, 10, 2);
    let kid = created["key"]["id"].as_str().unwrap();
    // Clock guard: today moved back from 26.06.2027, so reset it as an operator would.
    let mut tx = db::system_tx(&e.owner).await.unwrap();
    db::state::delete(&mut tx, db::state::CLOCK_LAST_SEEN)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let (st, _, _) = e
        .call(
            "DELETE",
            &format!("/api/admin/api-keys/{kid}"),
            Some(&admin),
            None,
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let (st, _, _) = get(&e, "/api/v1/classes", Some(&secret)).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED, "revoked key");
}

#[tokio::test]
async fn test_login_rate_limit_and_security_headers() {
    let e = env(d(2026, 10, 1)).await;
    e.school("Technikum 1", "admin@t1.pl").await;
    for _ in 0..10 {
        let (st, _, _) = e
            .call(
                "POST",
                "/api/auth/login",
                None,
                Some(json!({ "email": "admin@t1.pl", "password": "x" })),
            )
            .await;
        assert_eq!(st, StatusCode::UNAUTHORIZED);
    }
    let (st, body, _) = e
        .call(
            "POST",
            "/api/auth/login",
            None,
            Some(json!({ "email": "admin@t1.pl", "password": "admin-password-1" })),
        )
        .await;
    assert_eq!(
        (st, body["error"].clone()),
        (StatusCode::TOO_MANY_REQUESTS, json!("too_many_attempts"))
    );
    let (_, _, h) = get(&e, "/healthz", None).await;
    assert_eq!(h.get("x-frame-options").unwrap(), "DENY");
    assert_eq!(h.get("x-content-type-options").unwrap(), "nosniff");
}

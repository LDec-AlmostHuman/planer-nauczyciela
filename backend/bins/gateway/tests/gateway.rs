//! Gateway licence enforcement and task endpoints (mock provider).

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::{d, setup, task};
use gateway::Gateway;
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

async fn call(g: Gateway, code: Option<&str>) -> (StatusCode, Value) {
    let mut b = Request::builder()
        .method("POST")
        .uri("/v1/tasks/outline")
        .header("content-type", "application/json");
    if let Some(c) = code {
        b = b.header("x-licence-code", c);
    }
    let res = gateway::router(g)
        .oneshot(b.body(Body::from(task())).unwrap())
        .await
        .unwrap();
    let st = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (st, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

#[tokio::test]
async fn test_valid_licence_gets_outline_with_exact_total() {
    let (g, good, _) = setup(d(2026, 10, 1));
    let (st, body) = call(g, Some(&good)).await;
    assert_eq!(st, StatusCode::OK);
    let sum: u64 = body["outline"]["units"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| u["lessons"].as_u64().unwrap())
        .sum();
    assert_eq!(sum, 121);
}

#[tokio::test]
async fn test_missing_forged_and_expired_codes_are_rejected() {
    let (g, good, forged) = setup(d(2026, 10, 1));
    assert_eq!(call(g.clone(), None).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(call(g, Some(&forged)).await.0, StatusCode::FORBIDDEN);
    let (expired, _, _) = setup(d(2027, 7, 1));
    let (st, body) = call(
        Gateway {
            keys: expired.keys.clone(),
            ..expired
        },
        Some(&good),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN, "{body}");
}

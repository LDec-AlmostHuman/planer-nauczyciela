//! Phase 21: tasks with the teacher's or school's own Claude / OpenAI key.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::{d, setup, task};
use gateway::own::{provider_err, resolve};
use http_body_util::BodyExt;
use llm::LlmError;
use tower::ServiceExt;

async fn call(g: gateway::Gateway, headers: &[(&str, &str)]) -> (StatusCode, String) {
    let mut rb = Request::post("/v1/tasks/outline").header("content-type", "application/json");
    for (k, v) in headers {
        rb = rb.header(*k, *v);
    }
    let res = gateway::router(g)
        .oneshot(rb.body(Body::from(task())).unwrap())
        .await
        .unwrap();
    let st = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (st, String::from_utf8_lossy(&body).into())
}

#[tokio::test]
async fn test_without_own_key_headers_the_gateway_provider_runs() {
    let (g, good, _) = setup(d(2026, 10, 1));
    let (st, body) = call(g, &[("x-licence-code", &good), ("x-ai-provider", "local")]).await;
    assert_eq!(st, StatusCode::OK, "{body}");
}

#[tokio::test]
async fn test_own_keys_are_refused_when_the_gateway_does_not_allow_them() {
    let (mut g, good, _) = setup(d(2026, 10, 1));
    g.own_keys = false;
    let (st, body) = call(
        g,
        &[
            ("x-licence-code", &good),
            ("x-ai-provider", "anthropic"),
            ("x-ai-key", "sk-ant-test"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert!(body.contains("own_keys_disabled"), "{body}");
}

#[tokio::test]
async fn test_unknown_provider_or_missing_key_is_refused_before_any_call() {
    let (g, good, _) = setup(d(2026, 10, 1));
    let (st, body) = call(
        g.clone(),
        &[
            ("x-licence-code", &good),
            ("x-ai-provider", "gemini"),
            ("x-ai-key", "k"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{body}");
    let (st, body) = call(g, &[("x-licence-code", &good), ("x-ai-provider", "openai")]).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED, "{body}");
    assert!(body.contains("provider_key_rejected"), "{body}");
}

#[test]
fn test_same_key_reuses_one_provider() {
    let (g, _, _) = setup(d(2026, 10, 1));
    let mut h = axum::http::HeaderMap::new();
    h.insert("x-ai-provider", "anthropic".parse().unwrap());
    h.insert("x-ai-key", "sk-ant-test".parse().unwrap());
    let a = resolve(&g, &h).expect("provider");
    let b = resolve(&g, &h).expect("provider");
    assert!(std::sync::Arc::ptr_eq(&a, &b));
    assert_eq!(a.name(), "anthropic");
}

#[tokio::test]
async fn test_limits_credit_and_key_answers_for_the_portal() {
    let r = provider_err(&LlmError::RateLimited(42)).expect("answer");
    assert_eq!(r.status(), StatusCode::TOO_MANY_REQUESTS);
    let body = r.into_body().collect().await.unwrap().to_bytes();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(v["error"], "provider_rate_limited");
    assert_eq!(v["retry_after"], 42);
    let q = provider_err(&LlmError::Quota("credit".into())).expect("answer");
    assert_eq!(q.status(), StatusCode::PAYMENT_REQUIRED);
    assert!(provider_err(&LlmError::KeyRejected).is_some());
    assert!(provider_err(&LlmError::BadResponse("x".into())).is_none());
}

#[tokio::test]
async fn test_daily_budget_guards_only_the_gateway_model() {
    // Phase 21: an own key is paid by the teacher - the licence's budget for the gateway's model
    // does not stop it (here the "provider" is unreachable, so it ends as model_unavailable).
    let (mut g, good, _) = setup(d(2026, 10, 1));
    g.budget = std::sync::Arc::new(gateway::budget::Budget::new(0));
    g.own_base = Some("http://127.0.0.1:9".into());
    let (st, body) = call(g.clone(), &[("x-licence-code", &good)]).await;
    assert_eq!(st, StatusCode::TOO_MANY_REQUESTS, "{body}");
    let (st, body) = call(
        g,
        &[
            ("x-licence-code", &good),
            ("x-ai-provider", "anthropic"),
            ("x-ai-key", "sk-ant-test-0001"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE, "{body}");
}

//! Phase 21 (2026-12-10): the teacher's own Claude key, end to end against a mock provider -
//! a wrong key is refused, a good one is stored encrypted, a rate limit pauses the jobs (they
//! resume by themselves or on "Odśwież"), and without the key the gateway's model runs again.

mod common;

use api::generation::worker::{Step, step};
use axum::Json;
use axum::Router;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use common::{d, env_with};
use serde_json::{Value, json};

const GOOD: &str = "sk-ant-test-limited-0002";
const BAD: &str = "sk-ant-test-wrong-0001";

fn key(h: &HeaderMap) -> &str {
    h.get("x-api-key")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
}

fn rejected() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({ "type": "error",
            "error": { "type": "authentication_error", "message": "invalid x-api-key" } })),
    )
        .into_response()
}

/// A provider that knows one key, whose rate limit is always used up.
async fn mock_provider() -> String {
    let app = Router::new()
        .route(
            "/v1/models",
            get(|h: HeaderMap| async move {
                if key(&h) == GOOD {
                    Json(json!({ "data": [ { "id": "claude-opus-5-5" } ] })).into_response()
                } else {
                    rejected()
                }
            }),
        )
        .route(
            "/v1/messages",
            post(|h: HeaderMap| async move {
                if key(&h) != GOOD {
                    return rejected();
                }
                (
                    StatusCode::TOO_MANY_REQUESTS,
                    [("retry-after", "120")],
                    Json(json!({ "type": "error",
                        "error": { "type": "rate_limit_error", "message": "slow down" } })),
                )
                    .into_response()
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{addr}")
}

#[tokio::test]
async fn test_own_key_is_checked_stored_encrypted_and_limits_pause_jobs() {
    let e = env_with(d(2026, 10, 1), Some(mock_provider().await)).await;
    let (t, class_id) = e.polish_class("ai1").await;
    let pid = e.ready_programme(&t, &class_id, 0).await;

    // A wrong key is refused before anything is stored.
    let (st, body, _) = e
        .call(
            "PUT",
            "/api/ai/own",
            Some(&t),
            Some(json!({ "provider": "anthropic", "key": BAD })),
        )
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(body["error"], "provider_key_rejected", "{body}");
    // Gemini is listed but cannot be chosen yet.
    let (st, _, _) = e
        .call(
            "PUT",
            "/api/ai/own",
            Some(&t),
            Some(json!({ "provider": "gemini", "key": GOOD })),
        )
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    let saved = e
        .put_json(
            &t,
            "/api/ai/own",
            json!({ "provider": "anthropic", "key": GOOD }),
        )
        .await;
    assert_eq!(saved["ok"], true, "{saved}");
    let ai = e.get_json(&t, "/api/ai").await;
    assert_eq!(ai["effective"], "anthropic", "{ai}");
    assert_eq!(ai["own"]["key_hint"], "…0002", "{ai}");
    assert!(
        !ai.to_string().contains(GOOD),
        "the key is never shown again"
    );
    let check = e
        .post_json(
            &t,
            "/api/ai/check",
            Some(json!({ "provider": "anthropic" })),
        )
        .await;
    assert_eq!(check["models"][0], "claude-opus-5-5", "{check}");
    let stored: Vec<u8> = sqlx::query_scalar("SELECT api_key_enc FROM ai_settings")
        .fetch_one(&e.owner)
        .await
        .unwrap();
    assert!(
        !stored.windows(GOOD.len()).any(|w| w == GOOD.as_bytes()),
        "stored encrypted"
    );

    // The provider's limit: the job waits instead of failing.
    e.post_json(&t, &format!("/api/programmes/{pid}/fill"), None)
        .await;
    assert_eq!(step(&e.state).await.unwrap(), Step::Worked);
    let p = e.get_json(&t, "/api/ai/paused").await;
    assert_eq!(p["paused"][0]["reason"], "rate_limit", "{p}");
    assert!(p["paused"][0]["jobs"].as_i64().unwrap() >= 1, "{p}");
    let attempts: i32 =
        sqlx::query_scalar("SELECT attempts FROM generation_jobs WHERE paused IS NOT NULL LIMIT 1")
            .fetch_one(&e.owner)
            .await
            .unwrap();
    assert_eq!(attempts, 0, "waiting for a limit is not a failed attempt");
    let prog = e
        .get_json(&t, &format!("/api/classes/{class_id}/programme"))
        .await;
    assert!(
        prog["jobs"]
            .as_array()
            .unwrap()
            .iter()
            .all(|j| j["status"] != "failed"),
        "{prog}"
    );

    // "Odśwież" makes them ready at once; without the own key the gateway's model finishes.
    let r = e.post_json(&t, "/api/ai/resume", None).await;
    assert!(r["resumed"].as_u64().unwrap() >= 1, "{r}");
    let (st, _, _) = e.call("DELETE", "/api/ai/own", Some(&t), None).await;
    assert_eq!(st, StatusCode::OK);
    e.drain().await;
    let prog = e
        .get_json(&t, &format!("/api/classes/{class_id}/programme"))
        .await;
    assert!(
        prog["jobs"]
            .as_array()
            .unwrap()
            .iter()
            .all(|j| j["status"] == "done"),
        "{prog}"
    );
    let p = e.get_json(&t, "/api/ai/paused").await;
    assert_eq!(p["paused"], json!([]), "{p}");
}

#[tokio::test]
async fn test_cloud_kit_without_a_key_fails_with_a_clear_reason() {
    // A kit started for Claude / OpenAI has no local model - a job without a key must say so
    // at once instead of waiting for Bielik.
    let mut e = env_with(d(2026, 10, 1), None).await;
    let mut config = (*e.state.config).clone();
    config.kit_ai = "cloud".into();
    e.state.config = std::sync::Arc::new(config);
    let (t, class_id) = e.polish_class("ai2").await;
    let url = format!("/api/classes/{class_id}/programme");
    let body = json!({ "prompt": "Przygotuj do matury", "reserve": 0 });
    let (st, _, _) = e.call("POST", &url, Some(&t), Some(body)).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(step(&e.state).await.unwrap(), Step::Worked);
    let p: Value = e.get_json(&t, &url).await;
    let job = &p["jobs"][0];
    assert_eq!(job["status"], "failed", "{p}");
    assert_eq!(job["error"], "ai_key_missing", "{p}");
}

//! 2026-11-10: a model that is not ready yet is "unavailable" (the portal waits), and a running
//! task's live progress is shown to its own licence.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::{d, setup, task};
use http_body_util::BodyExt;
use llm::Provider;
use serde_json::Value;
use std::sync::Arc;
use tower::ServiceExt;

async fn call(g: gateway::Gateway, code: &str) -> (StatusCode, Value) {
    let req = Request::builder()
        .method("POST")
        .uri("/v1/tasks/outline")
        .header("content-type", "application/json")
        .header("x-licence-code", code)
        .body(Body::from(task()))
        .unwrap();
    let res = gateway::router(g).oneshot(req).await.unwrap();
    let st = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (st, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

#[tokio::test]
async fn test_model_not_reachable_yet_is_unavailable_not_failed() {
    // 2026-11-10 (kit rehearsal): on a first start the model is still downloading or loading;
    // the portal must see 503 (wait and retry), not 502 (job failed).
    let (mut g, good, _) = setup(d(2026, 10, 1));
    let cfg = llm::ProviderConfig {
        kind: "openai".into(),
        base_url: "http://127.0.0.1:9".into(),
        api_key: String::new(),
        models: ["bielik".into(), "bielik".into(), "bielik".into()],
        timeout_secs: 5,
        json_mode: llm::JsonMode::Schema,
    };
    g.provider = Arc::new(Provider::from_config(&cfg).unwrap());
    let (st, body) = call(g, &good).await;
    assert_eq!(
        (st, body["error"].as_str()),
        (StatusCode::SERVICE_UNAVAILABLE, Some("model_unavailable"))
    );
}

/// A model server that streams its answer slowly (one piece every 150 ms).
async fn slow_model() -> String {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut s, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut buf = vec![0u8; 1 << 20];
                let _ = s.read(&mut buf).await;
                let head = "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n";
                let _ = s.write_all(head.as_bytes()).await;
                for _ in 0..40 {
                    tokio::time::sleep(std::time::Duration::from_millis(150)).await;
                    let _ = s
                        .write_all(b"data: {\"content\":\"x\",\"stop\":false}\n\n")
                        .await;
                }
            });
        }
    });
    format!("http://{addr}")
}

#[tokio::test]
async fn test_progress_of_a_running_task_for_its_own_licence_only() {
    // 2026-11-10: the portal shows the model writing (tokens, speed, time left).
    let (mut g, good, _) = setup(d(2026, 10, 1));
    let cfg = llm::ProviderConfig {
        kind: "openai".into(),
        base_url: slow_model().await,
        api_key: String::new(),
        models: ["bielik".into(), "bielik".into(), "bielik".into()],
        timeout_secs: 30,
        json_mode: llm::JsonMode::Schema,
    };
    g.provider = Arc::new(Provider::from_config(&cfg).unwrap());
    let run = {
        let (g, good) = (g.clone(), good.clone());
        tokio::spawn(async move {
            let req = Request::builder()
                .method("POST")
                .uri("/v1/tasks/outline")
                .header("content-type", "application/json")
                .header("x-licence-code", good)
                .header("x-job-id", "0b7c4a52-0000-4000-8000-000000000001")
                .body(Body::from(task()))
                .unwrap();
            let _ = gateway::router(g).oneshot(req).await;
        })
    };
    tokio::time::sleep(std::time::Duration::from_millis(3500)).await;
    let progress = |code: String| {
        let g = g.clone();
        async move {
            let req = Request::builder()
                .uri("/v1/progress/0b7c4a52-0000-4000-8000-000000000001")
                .header("x-licence-code", code)
                .body(Body::empty())
                .unwrap();
            let res = gateway::router(g).oneshot(req).await.unwrap();
            let st = res.status();
            let bytes = res.into_body().collect().await.unwrap().to_bytes();
            (
                st,
                serde_json::from_slice::<Value>(&bytes).unwrap_or(Value::Null),
            )
        }
    };
    let (st, s) = progress(good).await;
    assert_eq!(st, StatusCode::OK, "{s}");
    assert_eq!(s["phase"], "writing");
    assert!(s["tokens"].as_u64().unwrap() >= 10, "{s}");
    assert!(
        s["phase_secs"].as_u64().unwrap() <= s["elapsed_secs"].as_u64().unwrap(),
        "{s}"
    );
    // A first task has no figures yet: speed and time left come after 20 s of writing (the page
    // says it is estimating); later tasks start from the last measured figures.
    assert!(
        s["tokens_per_sec"].is_null() && s["eta_secs"].is_null(),
        "{s}"
    );
    // Another school's licence does not see it.
    let other = setup(d(2026, 10, 1)).1;
    assert_eq!(progress(other).await.0, StatusCode::FORBIDDEN);
    run.abort();
}

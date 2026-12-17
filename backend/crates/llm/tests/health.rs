//! The OpenAI-compatible provider probes a local model server's `/health` (llama.cpp: 503 while
//! the model loads, 200 when ready) - Phase 15 status lights. A tiny raw HTTP server stands in.

use llm::{ModelState, Provider, ProviderConfig};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// Serve one fixed status line to every connection; returns the base URL.
async fn server(status: &'static str) -> String {
    routed(status, status).await
}

/// Answer `/health` with one status and every other path with another.
async fn routed(health: &'static str, other: &'static str) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut s, _)) = listener.accept().await {
            let mut buf = [0u8; 1024];
            let n = s.read(&mut buf).await.unwrap_or(0);
            let status = if String::from_utf8_lossy(&buf[..n]).starts_with("GET /health") {
                health
            } else {
                other
            };
            let res =
                format!("HTTP/1.1 {status}\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{{}}");
            let _ = s.write_all(res.as_bytes()).await;
        }
    });
    format!("http://{addr}")
}

fn provider(base_url: String) -> Provider {
    Provider::from_config(&ProviderConfig {
        kind: "openai".into(),
        base_url,
        api_key: String::new(),
        models: ["bielik".into(), "bielik".into(), "bielik".into()],
        timeout_secs: 5,
        json_mode: llm::JsonMode::Off,
    })
    .unwrap()
}

#[tokio::test]
async fn test_local_model_states() {
    assert_eq!(
        provider(server("200 OK").await).state().await,
        ModelState::Ready
    );
    let loading = provider(server("503 Service Unavailable").await)
        .state()
        .await;
    assert_eq!(loading, ModelState::Loading);
    assert_eq!(
        provider("http://127.0.0.1:9".into()).state().await,
        ModelState::Down
    );
    assert_eq!(
        provider(server("200 OK").await).model_label().as_deref(),
        Some("bielik")
    );
}

#[tokio::test]
async fn test_server_without_health_uses_the_model_list() {
    // Docker Model Runner: no /health, the OpenAI model list answers.
    let dmr = provider(routed("404 Not Found", "200 OK").await)
        .state()
        .await;
    assert_eq!(dmr, ModelState::Ready);
    let broken = provider(routed("404 Not Found", "500 Internal Server Error").await)
        .state()
        .await;
    assert_eq!(broken, ModelState::Down);
}

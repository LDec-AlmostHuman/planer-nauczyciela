//! 2026-11-10 kit rehearsal: one of the requirements map's many short requests failed with "error
//! sending request" (a kept-alive connection the local server had just closed), the job went back
//! to the queue and the unit was written again. A request that never reached the server is now
//! sent again. The test server drops its first connection without answering, then answers.

use llm::{Hint, JsonMode, LlmError, Provider, ProviderConfig, Request, Tier};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

async fn flaky_server(drop_first: u32) -> (String, Arc<AtomicU32>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let seen = Arc::new(AtomicU32::new(0));
    let count = seen.clone();
    tokio::spawn(async move {
        while let Ok((mut s, _)) = listener.accept().await {
            let n = count.fetch_add(1, Ordering::SeqCst);
            if n < drop_first {
                drop(s); // closed before any answer, like a stale keep-alive connection
                continue;
            }
            let mut buf = vec![0u8; 65536];
            let _ = s.read(&mut buf).await;
            let body = "data: {\"content\":\"{}\",\"stop\":false}\n\n\
data: {\"content\":\"\",\"stop\":true,\"tokens_predicted\":1,\"tokens_evaluated\":3}\n\n";
            let head =
                "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n";
            let _ = s.write_all(format!("{head}{body}").as_bytes()).await;
        }
    });
    (format!("http://{addr}"), seen)
}

fn provider(base_url: String) -> Provider {
    Provider::from_config(&ProviderConfig {
        kind: "openai".into(),
        base_url,
        api_key: String::new(),
        models: ["m".into(), "m".into(), "m".into()],
        timeout_secs: 5,
        json_mode: JsonMode::Schema,
    })
    .unwrap()
}

fn request() -> Request {
    Request {
        tier: Tier::Lessons,
        system: "s".into(),
        user: "u".into(),
        schema: serde_json::json!({ "type": "object" }),
        max_tokens: 10,
        hint: Hint::RequirementsJudge { requirement: 1 },
    }
}

#[tokio::test]
async fn test_a_request_dropped_before_the_answer_is_sent_again() {
    let (url, seen) = flaky_server(1).await;
    let c = provider(url).complete(&request()).await.unwrap();
    assert_eq!(c.text, "{}");
    assert_eq!(seen.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn test_a_server_that_never_answers_is_reported_after_the_retries() {
    let (url, seen) = flaky_server(100).await;
    let e = provider(url).complete(&request()).await.unwrap_err();
    assert!(matches!(e, LlmError::Send(_)), "{e:?}");
    assert_eq!(seen.load(Ordering::SeqCst), 4, "the first try and 3 more");
}

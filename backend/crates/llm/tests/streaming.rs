//! 2026-11-10: answers are streamed (server-sent events) and every piece reaches the progress -
//! llama.cpp `/completion`, OpenAI-compatible chat (Docker Model Runner, vLLM) and Anthropic.
//! A tiny raw HTTP server sends a fixed event stream in small chunks.

use llm::progress::{Progress, scope, snapshot};
use llm::{Hint, JsonMode, Provider, ProviderConfig, Request, Tier};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// Serve `body` as an event stream, written a few bytes at a time; returns the base URL.
async fn sse_server(body: String) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut s, _)) = listener.accept().await {
            let mut buf = vec![0u8; 65536];
            let _ = s.read(&mut buf).await;
            let head =
                "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n";
            let _ = s.write_all(head.as_bytes()).await;
            for chunk in body.as_bytes().chunks(7) {
                let _ = s.write_all(chunk).await;
                let _ = s.flush().await;
            }
        }
    });
    format!("http://{addr}")
}

fn provider(kind: &str, base_url: String, json_mode: JsonMode) -> Provider {
    Provider::from_config(&ProviderConfig {
        kind: kind.into(),
        base_url,
        api_key: "k".into(),
        models: ["m".into(), "m".into(), "m".into()],
        timeout_secs: 5,
        json_mode,
    })
    .unwrap()
}

fn request() -> Request {
    Request {
        tier: Tier::Lessons,
        system: "s".into(),
        user: "u".into(),
        schema: serde_json::json!({ "type": "object" }),
        max_tokens: 100,
        hint: Hint::Lesson {
            topic: "t".into(),
            codes: vec![],
        },
    }
}

fn events(pieces: &[&str], fields: impl Fn(&str) -> String, last: &str) -> String {
    let mut s: String = pieces
        .iter()
        .map(|p| format!("data: {}\n\n", fields(p)))
        .collect();
    s.push_str(&format!("data: {last}\n\n"));
    s
}

const PIECES: [&str; 4] = [
    "{\\\"lessons\\\":[{\\\"topic\\\":\\\"A\\\"}",
    ",{\\\"top",
    "ic\\\":\\\"B\\\"}",
    "]}",
];

async fn run(p: Provider) -> (llm::Completion, llm::progress::Snapshot) {
    let prog = Progress::new();
    let c = scope(prog.clone(), async {
        llm::progress::set_total(2);
        llm::progress::set_request(2, 2);
        p.complete(&request()).await.unwrap()
    })
    .await;
    (c, snapshot(&prog))
}

#[tokio::test]
async fn test_llamacpp_completion_stream() {
    let body = events(
        &PIECES,
        |p| format!("{{\"content\":\"{p}\",\"stop\":false}}"),
        "{\"content\":\"\",\"stop\":true,\"tokens_predicted\":4,\"tokens_evaluated\":9}",
    );
    let (c, s) = run(provider("openai", sse_server(body).await, JsonMode::Schema)).await;
    assert_eq!(
        c.text,
        "{\"lessons\":[{\"topic\":\"A\"},{\"topic\":\"B\"}]}"
    );
    assert_eq!((c.input_tokens, c.output_tokens), (9, 4));
    assert_eq!(s.tokens, 4);
}

#[tokio::test]
async fn test_openai_chat_stream() {
    let body = events(
        &PIECES,
        |p| format!("{{\"model\":\"bielik\",\"choices\":[{{\"delta\":{{\"content\":\"{p}\"}}}}]}}"),
        "{\"choices\":[],\"usage\":{\"prompt_tokens\":9,\"completion_tokens\":4}}\n\ndata: [DONE]",
    );
    let (c, s) = run(provider("openai", sse_server(body).await, JsonMode::Off)).await;
    assert_eq!(
        c.text,
        "{\"lessons\":[{\"topic\":\"A\"},{\"topic\":\"B\"}]}"
    );
    assert_eq!(
        (c.input_tokens, c.output_tokens, c.model.as_str()),
        (9, 4, "bielik")
    );
    assert_eq!(s.tokens, 4);
}

#[tokio::test]
async fn test_anthropic_messages_stream() {
    let mut body = String::from(
        "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"model\":\"claude\",\"usage\":{\"input_tokens\":9}}}\n\n",
    );
    for p in PIECES {
        body.push_str(&format!(
            "event: content_block_delta\ndata: {{\"type\":\"content_block_delta\",\"delta\":{{\"type\":\"text_delta\",\"text\":\"{p}\"}}}}\n\n"
        ));
    }
    body.push_str("data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":12}}\n\n");
    let (c, s) = run(provider("anthropic", sse_server(body).await, JsonMode::Off)).await;
    assert_eq!(
        c.text,
        "{\"lessons\":[{\"topic\":\"A\"},{\"topic\":\"B\"}]}"
    );
    assert_eq!(
        (c.input_tokens, c.output_tokens, c.model.as_str()),
        (9, 12, "claude")
    );
    assert!(s.tokens >= 4);
}

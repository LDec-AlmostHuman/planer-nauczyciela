//! 2026-12-12: the teacher's own OpenAI key, as a new account meets it - GPT-5 is not streamed
//! for an organization that is not verified, and its hidden reasoning counts in the limit.
//! A tiny raw HTTP server plays OpenAI and keeps what it was asked.

use llm::{Hint, JsonMode, LlmError, Provider, ProviderConfig, Request, Tier};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

type Asked = Arc<Mutex<Vec<Value>>>;

/// Answers a streamed request with `refusal` (400) and any other with a whole answer.
async fn openai(refusal: Value) -> (String, Asked) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let asked: Asked = Arc::default();
    let seen = asked.clone();
    tokio::spawn(async move {
        while let Ok((mut s, _)) = listener.accept().await {
            let body = read_body(&mut s).await;
            let streamed = body["stream"] == true;
            seen.lock().unwrap().push(body);
            let (status, answer) = if streamed {
                ("400 Bad Request", refusal.clone())
            } else {
                (
                    "200 OK",
                    json!({ "model": "gpt-5-2026", "choices": [ { "message": {
                    "content": "{\"a\":1}" } } ],
                    "usage": { "prompt_tokens": 11, "completion_tokens": 700 } }),
                )
            };
            let answer = answer.to_string();
            let head = format!(
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                answer.len()
            );
            let _ = s.write_all(head.as_bytes()).await;
            let _ = s.write_all(answer.as_bytes()).await;
        }
    });
    (format!("http://{addr}"), asked)
}

async fn read_body(s: &mut tokio::net::TcpStream) -> Value {
    let mut got = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let n = s.read(&mut buf).await.unwrap_or(0);
        got.extend_from_slice(&buf[..n]);
        let text = String::from_utf8_lossy(&got).into_owned();
        if let Some((_, body)) = text.split_once("\r\n\r\n")
            && let Ok(v) = serde_json::from_str(body)
        {
            return v;
        }
        assert!(n > 0, "request ended early");
    }
}

async fn ask(base_url: String) -> Result<llm::Completion, LlmError> {
    Provider::from_config(&ProviderConfig {
        kind: "openai".into(),
        base_url,
        api_key: "k".into(),
        models: ["gpt-5".into(), "gpt-5".into(), "gpt-5".into()],
        timeout_secs: 5,
        json_mode: JsonMode::StrictSchema,
    })
    .unwrap()
    .complete(&Request {
        tier: Tier::Lessons,
        system: "s".into(),
        user: "u".into(),
        schema: json!({ "type": "object" }),
        max_tokens: 600,
        hint: Hint::Lesson {
            topic: "t".into(),
            codes: vec![],
        },
    })
    .await
}

#[tokio::test]
async fn test_refused_streaming_is_asked_again_in_one_piece() {
    let (base, asked) = openai(json!({ "error": {
        "message": "Your organization must be verified to stream this model.",
        "type": "invalid_request_error", "param": "stream", "code": "unsupported_value" } }))
    .await;
    let c = ask(base).await.unwrap();
    assert_eq!(c.text, "{\"a\":1}");
    assert_eq!((c.input_tokens, c.output_tokens), (11, 700));
    assert_eq!(c.model, "gpt-5-2026");
    let asked = asked.lock().unwrap();
    assert_eq!(asked.len(), 2);
    assert_eq!(asked[0]["stream"], true);
    assert!(asked[1].get("stream").is_none() && asked[1].get("stream_options").is_none());
    for a in asked.iter() {
        assert_eq!(a["max_completion_tokens"], 25_600);
        assert!(a.get("max_tokens").is_none());
        assert_eq!(a["response_format"]["json_schema"]["strict"], true);
    }
}

#[tokio::test]
async fn test_another_400_is_an_error_and_is_not_repeated() {
    let (base, asked) = openai(json!({ "error": { "message": "bad schema",
        "type": "invalid_request_error", "param": "response_format", "code": null } }))
    .await;
    assert!(matches!(ask(base).await, Err(LlmError::Status(400, _))));
    assert_eq!(asked.lock().unwrap().len(), 1);
}

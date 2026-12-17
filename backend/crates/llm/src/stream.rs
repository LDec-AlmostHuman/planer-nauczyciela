//! Streamed answers (server-sent events), 2026-11-10: every piece is reported to `progress`, so
//! the teacher sees the model writing instead of a spinner. Same final result as a plain request.

use crate::types::LlmError;
use serde_json::Value;

/// Read an SSE response and call `f` with every `data:` JSON payload (until `[DONE]` or the end).
pub async fn sse(mut res: reqwest::Response, mut f: impl FnMut(&Value)) -> Result<(), LlmError> {
    let mut buf: Vec<u8> = Vec::new();
    while let Some(chunk) = res.chunk().await? {
        buf.extend_from_slice(&chunk);
        while let Some(pos) = buf.iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = buf.drain(..=pos).collect();
            if !data_line(&line, &mut f) {
                return Ok(());
            }
        }
    }
    data_line(&buf, &mut f);
    Ok(())
}

/// Handle one line; `false` after `[DONE]`.
fn data_line(line: &[u8], f: &mut impl FnMut(&Value)) -> bool {
    let line = String::from_utf8_lossy(line);
    let Some(data) = line.trim().strip_prefix("data:") else {
        return true;
    };
    let data = data.trim();
    if data == "[DONE]" {
        return false;
    }
    if let Ok(v) = serde_json::from_str::<Value>(data) {
        f(&v);
    }
    true
}

/// A non-success answer as an error. Phase 21: provider limits, credit and rejected keys get
/// their own errors, decided by the status and the error's type or code - never by the message
/// text, which providers change.
pub async fn error(res: reqwest::Response) -> LlmError {
    let status = res.status().as_u16();
    let retry_after = res
        .headers()
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse::<u64>().ok());
    let text = res.text().await.unwrap_or_default();
    classify(status, retry_after, &text)
}

/// Seconds to wait when a limit gives no `retry-after`, and the longest wait taken from one.
const DEFAULT_WAIT: u64 = 30;
const MAX_WAIT: u64 = 3600;

/// The error for a non-success status, its `retry-after` (seconds) and body.
pub fn classify(status: u16, retry_after: Option<u64>, body: &str) -> LlmError {
    let v = serde_json::from_str::<Value>(body).unwrap_or(Value::Null);
    let e = &v["error"];
    // Anthropic: `error.type`, `error.details.error_code`; OpenAI: `error.type`, `error.code`.
    let kind = e["type"].as_str().unwrap_or_default();
    let code = e["details"]["error_code"]
        .as_str()
        .or_else(|| e["code"].as_str())
        .unwrap_or_default();
    let wait = retry_after.unwrap_or(DEFAULT_WAIT).clamp(5, MAX_WAIT);
    match status {
        401 => LlmError::KeyRejected,
        403 if kind == "permission_error" || kind == "invalid_request_error" || e.is_object() => {
            LlmError::KeyRejected
        }
        402 => LlmError::Quota("credit".into()),
        429 if code == "enforced_spend_limit_reached" => LlmError::Quota("spend_limit".into()),
        429 if code == "insufficient_quota" || kind == "insufficient_quota" => {
            LlmError::Quota("credit".into())
        }
        429 => LlmError::RateLimited(wait),
        529 => LlmError::RateLimited(wait),
        _ => {
            let msg = if e.is_null() {
                body.to_string()
            } else {
                e.to_string()
            };
            LlmError::Status(status, msg)
        }
    }
}

/// OpenAI's 400 for a streamed request it would answer unstreamed: the error names the request's
/// field (`param: "stream"`), so the message text is not read here either.
pub fn streaming_refused(body: &str) -> bool {
    serde_json::from_str::<Value>(body).is_ok_and(|v| v["error"]["param"] == "stream")
}

/// Marks the request finished for `progress` on every way out (success, error, cancel).
pub struct RequestGuard;

impl RequestGuard {
    /// Start a request.
    pub fn start() -> RequestGuard {
        crate::progress::request_start();
        RequestGuard
    }
}

impl Drop for RequestGuard {
    fn drop(&mut self) {
        crate::progress::request_end();
    }
}

#[cfg(test)]
mod tests {
    use super::data_line;
    use serde_json::Value;

    #[test]
    fn test_data_lines() {
        let mut got: Vec<Value> = Vec::new();
        assert!(data_line(b"data: {\"content\":\"a\"}\n", &mut |v| got.push(v.clone())));
        assert!(data_line(b": keep-alive\n", &mut |v| got.push(v.clone())));
        assert!(!data_line(b"data: [DONE]\n", &mut |v| got.push(v.clone())));
        assert_eq!(got.len(), 1);
        assert_eq!(got[0]["content"], "a");
    }
}

#[cfg(test)]
mod classify_tests {
    use super::classify;
    use crate::types::LlmError;

    #[test]
    fn test_anthropic_rate_limit_waits_for_retry_after() {
        let body = r#"{"type":"error","error":{"type":"rate_limit_error","message":"slow down"}}"#;
        assert!(matches!(
            classify(429, Some(42), body),
            LlmError::RateLimited(42)
        ));
        assert!(matches!(
            classify(429, None, body),
            LlmError::RateLimited(30)
        ));
    }

    #[test]
    fn test_anthropic_spend_cap_and_billing_are_quota_not_rate_limits() {
        let cap = r#"{"type":"error","error":{"type":"rate_limit_error","message":"x","details":{"error_code":"enforced_spend_limit_reached"}}}"#;
        assert!(matches!(classify(429, Some(10), cap), LlmError::Quota(k) if k == "spend_limit"));
        let billing = r#"{"type":"error","error":{"type":"billing_error","message":"x"}}"#;
        assert!(matches!(classify(402, None, billing), LlmError::Quota(k) if k == "credit"));
    }

    #[test]
    fn test_openai_insufficient_quota_is_credit() {
        let body =
            r#"{"error":{"message":"x","type":"insufficient_quota","code":"insufficient_quota"}}"#;
        assert!(matches!(classify(429, None, body), LlmError::Quota(k) if k == "credit"));
        let rl = r#"{"error":{"message":"x","type":"requests","code":"rate_limit_exceeded"}}"#;
        assert!(matches!(
            classify(429, Some(3), rl),
            LlmError::RateLimited(5)
        ));
    }

    #[test]
    fn test_rejected_key_and_overload() {
        let body = r#"{"type":"error","error":{"type":"authentication_error","message":"x"}}"#;
        assert!(matches!(classify(401, None, body), LlmError::KeyRejected));
        assert!(matches!(
            classify(529, None, "{}"),
            LlmError::RateLimited(30)
        ));
    }

    #[test]
    fn test_local_server_errors_stay_status_errors() {
        // llama.cpp while loading: 503 - the gateway treats it as "model not ready".
        assert!(matches!(
            classify(503, None, "Loading model"),
            LlmError::Status(503, _)
        ));
        assert!(matches!(
            classify(403, None, "plain"),
            LlmError::Status(403, _)
        ));
    }
}

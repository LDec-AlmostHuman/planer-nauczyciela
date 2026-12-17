//! Anthropic Messages API (raw HTTP - there is no official Rust SDK).
//! Structured output via `output_config.format` (JSON schema). On the first-party API the
//! server-side refusal fallback is enabled (`fallbacks: "default"`).

use crate::ProviderConfig;
use crate::stream::{self, RequestGuard};
use crate::types::{Completion, LlmError, Request};
use serde_json::{Value, json};

/// Anthropic client.
#[derive(Debug, Clone)]
pub struct Client {
    http: reqwest::Client,
    base: String,
    key: String,
    models: [String; 3],
}

impl Client {
    /// Create a client.
    pub fn new(http: reqwest::Client, c: &ProviderConfig) -> Self {
        Self {
            http,
            base: c.base_url.trim_end_matches('/').into(),
            key: c.api_key.clone(),
            models: c.models.clone(),
        }
    }

    /// Run one request.
    pub async fn complete(&self, req: &Request) -> Result<Completion, LlmError> {
        let first_party = self.base.contains("api.anthropic.com");
        let mut body = json!({
            "model": self.models[req.tier.idx()],
            // 2026-12-12: with room for the model's thinking, which counts in the limit.
            "max_tokens": crate::cloud::anthropic_limit(req.max_tokens),
            "system": req.system,
            "messages": [{ "role": "user", "content": req.user }],
            // 2026-11-10: streamed, so the progress shows the model writing.
            "stream": true,
            "output_config": {
                "effort": "medium",
                "format": { "type": "json_schema", "schema": crate::json_text::cloud_schema(&req.schema) }
            }
        });
        let mut rb = self
            .http
            .post(format!("{}/v1/messages", self.base))
            .header("x-api-key", &self.key)
            .header("anthropic-version", "2023-06-01");
        if first_party {
            body["fallbacks"] = json!("default");
            rb = rb.header("anthropic-beta", "server-side-fallback-2026-07-01");
        }
        let _guard = RequestGuard::start();
        let res = rb.json(&body).send().await?;
        if !res.status().is_success() {
            return Err(stream::error(res).await);
        }
        let mut a = Answer::default();
        stream::sse(res, |v| a.event(v)).await?;
        if let Some((kind, msg)) = a.error {
            // Phase 21: an overload or limit in the middle of the stream waits like a 429/529.
            if kind == "overloaded_error" || kind == "rate_limit_error" {
                return Err(LlmError::RateLimited(30));
            }
            return Err(LlmError::BadResponse(msg));
        }
        if a.stop_reason == "refusal" {
            return Err(LlmError::BadResponse("refusal".into()));
        }
        if a.text.is_empty() {
            return Err(LlmError::BadResponse("no text block".into()));
        }
        Ok(Completion {
            text: a.text,
            input_tokens: a.input_tokens,
            output_tokens: a.output_tokens,
            model: a.model,
        })
    }
}

/// The streamed Messages answer, put together event by event.
#[derive(Default)]
struct Answer {
    text: String,
    model: String,
    stop_reason: String,
    input_tokens: u64,
    output_tokens: u64,
    /// Error event in the stream: type and message.
    error: Option<(String, String)>,
}

impl Answer {
    fn event(&mut self, v: &Value) {
        match v["type"].as_str().unwrap_or_default() {
            "message_start" => {
                self.model = v["message"]["model"].as_str().unwrap_or_default().into();
                self.input_tokens = v["message"]["usage"]["input_tokens"].as_u64().unwrap_or(0);
            }
            "content_block_delta" => {
                if let Some(t) = v["delta"]["text"].as_str() {
                    // A cloud delta holds a few tokens; about four characters per token.
                    crate::progress::on_text(t, (t.chars().count() as u64).div_ceil(4).max(1));
                    self.text.push_str(t);
                }
            }
            "message_delta" => {
                self.stop_reason = v["delta"]["stop_reason"]
                    .as_str()
                    .unwrap_or_default()
                    .into();
                self.output_tokens = v["usage"]["output_tokens"]
                    .as_u64()
                    .unwrap_or(self.output_tokens);
            }
            "error" => {
                self.error = Some((
                    v["error"]["type"].as_str().unwrap_or_default().into(),
                    v["error"]["message"].to_string(),
                ))
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_array_lengths_are_left_to_the_prompt() {
        let s = serde_json::json!({ "type": "object", "properties": { "lessons": {
            "type": "array", "minItems": 4, "maxItems": 4, "items": { "type": "object", "properties": {
                "tags": { "type": "array", "minItems": 1 } } } } } });
        let out = crate::json_text::cloud_schema(&s);
        assert!(out["properties"]["lessons"].get("minItems").is_none());
        assert!(out["properties"]["lessons"].get("maxItems").is_none());
        assert_eq!(
            out["properties"]["lessons"]["items"]["properties"]["tags"]["minItems"],
            1
        );
    }
}

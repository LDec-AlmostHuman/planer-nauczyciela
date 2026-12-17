//! OpenAI-compatible chat completions (Ollama, vLLM, Mistral, local Bielik/PLLuM servers).

use crate::ProviderConfig;
use crate::json_text::{JSON_GRAMMAR, JsonMode};
use crate::status::{ModelState, from_health};
use crate::stream::{self, RequestGuard};
use crate::types::{Completion, LlmError, Request};
use serde_json::{Value, json};

/// OpenAI-compatible client.
#[derive(Debug, Clone)]
pub struct Client {
    http: reqwest::Client,
    base: String,
    key: String,
    models: [String; 3],
    json_mode: JsonMode,
}

impl Client {
    /// Create a client.
    pub fn new(http: reqwest::Client, c: &ProviderConfig) -> Self {
        Self {
            http,
            base: c.base_url.trim_end_matches('/').into(),
            key: c.api_key.clone(),
            models: c.models.clone(),
            json_mode: c.json_mode,
        }
    }

    /// Phase 25 B5: no API key - a model server of our own (`ProviderConfig::api_key`).
    pub fn keyless(&self) -> bool {
        self.key.is_empty()
    }

    /// Model name for a tier index (0 outline, 1 lessons, 2 bulk).
    pub fn model(&self, idx: usize) -> &str {
        &self.models[idx.min(2)]
    }

    /// `GET /health` of the model server (llama.cpp: 200 loaded, 503 loading); servers without
    /// it (Docker Model Runner on a Mac - loads the model on the first request) answer 404 there,
    /// so `GET /v1/models` decides instead. Short timeouts.
    pub async fn health(&self) -> ModelState {
        let status = self.probe("health").await;
        if status == Some(404) {
            return from_health(self.probe("v1/models").await);
        }
        from_health(status)
    }

    async fn probe(&self, path: &str) -> Option<u16> {
        let res = self
            .http
            .get(format!("{}/{path}", self.base))
            .timeout(std::time::Duration::from_secs(3))
            .send()
            .await;
        res.ok().map(|r| r.status().as_u16())
    }

    /// Run one request. The schema is appended to the system prompt and JSON mode is requested.
    pub async fn complete(&self, req: &Request) -> Result<Completion, LlmError> {
        // Phase 21: with OpenAI's strict structured output the schema is in `response_format`.
        let system = if self.json_mode == JsonMode::StrictSchema {
            req.system.clone()
        } else {
            format!(
                "{}\n\nOdpowiedz wyłącznie obiektem JSON zgodnym ze schematem:\n{}",
                req.system, req.schema
            )
        };
        if self.json_mode == JsonMode::Schema {
            return self.complete_schema(req, &system).await;
        }
        let mut body = json!({
            "model": self.models[req.tier.idx()],
            "max_tokens": req.max_tokens,
            // 2026-11-10: streamed, so the progress shows the model writing.
            "stream": true,
            "stream_options": { "include_usage": true },
            "messages": [
                { "role": "system", "content": system },
                { "role": "user", "content": req.user }
            ]
        });
        match self.json_mode {
            JsonMode::ResponseFormat => body["response_format"] = json!({ "type": "json_object" }),
            // Phase 16: the request's own schema as a grammar (required fields enforced); the
            // generic JSON grammar only if the schema uses something the converter lacks.
            JsonMode::Grammar => {
                body["grammar"] = json!(
                    crate::schema_gbnf::grammar(&req.schema).unwrap_or_else(|| JSON_GRAMMAR.into())
                )
            }
            // Phase 21: OpenAI itself - strict schema, and its newer models take only
            // `max_completion_tokens`.
            JsonMode::StrictSchema => {
                body["response_format"] = json!({ "type": "json_schema", "json_schema": {
                    "name": "odpowiedz", "strict": true,
                    "schema": crate::json_text::cloud_schema(&req.schema) } });
                // 2026-12-12: with room for the model's hidden reasoning (`cloud::openai_limit`).
                if let Some(o) = body.as_object_mut() {
                    o.remove("max_tokens");
                }
                body["max_completion_tokens"] = json!(crate::cloud::openai_limit(
                    &self.models[req.tier.idx()],
                    req.max_tokens
                ));
            }
            JsonMode::Off | JsonMode::Schema => {}
        }
        let _guard = RequestGuard::start();
        let mut res = self.chat(&body).send().await?;
        if res.status() == reqwest::StatusCode::BAD_REQUEST
            && self.json_mode == JsonMode::StrictSchema
        {
            let text = res.text().await.unwrap_or_default();
            if !stream::streaming_refused(&text) {
                return Err(stream::classify(400, None, &text));
            }
            // 2026-12-12: OpenAI streams its newer models (GPT-5) only for a verified
            // organization, which a teacher's new account is not. The same request in one piece
            // works - the teacher only does not see the text growing.
            tracing::info!("provider refused streaming - asking for the whole answer");
            if let Some(o) = body.as_object_mut() {
                o.remove("stream");
                o.remove("stream_options");
            }
            res = self.chat(&body).send().await?;
            if !res.status().is_success() {
                return Err(stream::error(res).await);
            }
            return whole_answer(&res.json().await?);
        }
        if !res.status().is_success() {
            return Err(stream::error(res).await);
        }
        let (mut text, mut usage, mut model) = (String::new(), Value::Null, String::new());
        stream::sse(res, |v| {
            if let Some(piece) = v["choices"][0]["delta"]["content"].as_str() {
                crate::progress::on_text(piece, 1);
                text.push_str(piece);
            }
            if v["usage"].is_object() {
                usage = v["usage"].clone();
            }
            if let Some(m) = v["model"].as_str() {
                model = m.to_string();
            }
        })
        .await?;
        if text.is_empty() {
            return Err(LlmError::BadResponse("no content".into()));
        }
        Ok(Completion {
            // Without JSON mode a local model may add a fence or a sentence around the object.
            text: crate::json_text::extract(&text).to_string(),
            input_tokens: usage["prompt_tokens"].as_u64().unwrap_or(0),
            output_tokens: usage["completion_tokens"].as_u64().unwrap_or(0),
            model,
        })
    }

    /// A chat completions request with `body` and the key.
    fn chat(&self, body: &Value) -> reqwest::RequestBuilder {
        let rb = self
            .http
            .post(format!("{}/v1/chat/completions", self.base))
            .json(body);
        if self.key.is_empty() {
            rb
        } else {
            rb.bearer_auth(&self.key)
        }
    }

    /// llama.cpp raw completion with the schema enforced (see `llamacpp`).
    async fn complete_schema(&self, req: &Request, system: &str) -> Result<Completion, LlmError> {
        let mut rb = self
            .http
            .post(format!("{}/completion", self.base))
            .json(&crate::llamacpp::body(req, system));
        if !self.key.is_empty() {
            rb = rb.bearer_auth(&self.key);
        }
        let _guard = RequestGuard::start();
        let res = rb.send().await?;
        if !res.status().is_success() {
            return Err(stream::error(res).await);
        }
        // Streamed pieces are joined; the last event carries the token counts.
        let mut text = String::new();
        let mut last = Value::Null;
        stream::sse(res, |v| {
            if let Some(piece) = v["content"].as_str().filter(|p| !p.is_empty()) {
                crate::progress::on_text(piece, 1);
                text.push_str(piece);
            }
            if v["stop"] == true {
                last = v.clone();
            }
        })
        .await?;
        last["content"] = Value::String(text);
        crate::llamacpp::completion(&last, &self.models[req.tier.idx()])
    }
}

/// The answer of a request that was not streamed.
fn whole_answer(v: &Value) -> Result<Completion, LlmError> {
    let text = v["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or_default();
    if text.is_empty() {
        return Err(LlmError::BadResponse("no content".into()));
    }
    let tokens = v["usage"]["completion_tokens"].as_u64().unwrap_or(0);
    crate::progress::on_text(text, tokens);
    Ok(Completion {
        text: crate::json_text::extract(text).to_string(),
        input_tokens: v["usage"]["prompt_tokens"].as_u64().unwrap_or(0),
        output_tokens: tokens,
        model: v["model"].as_str().unwrap_or_default().to_string(),
    })
}

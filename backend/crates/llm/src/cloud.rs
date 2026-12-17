//! Phase 21 (2026-12-10): providers a school or a teacher brings with their own API key - Claude
//! (Anthropic) and ChatGPT (OpenAI). Gemini is only an inactive entry in the portal for now
//! (the user, 2026-12-10), so it has nothing here.

use crate::json_text::JsonMode;
use crate::{LlmError, ProviderConfig};
use serde_json::Value;

/// Providers that take the teacher's or school's own key.
pub const OWN_KEY_PROVIDERS: [&str; 2] = ["anthropic", "openai"];

/// Model used when the setting leaves it empty (Anthropic: its current default model; OpenAI:
/// to be confirmed by the user - the settings page lists the models the key can use).
pub fn default_model(kind: &str) -> &'static str {
    match kind {
        "anthropic" => "claude-opus-5-5",
        _ => "gpt-5",
    }
}

fn base_url(kind: &str) -> &'static str {
    match kind {
        "anthropic" => "https://api.anthropic.com",
        _ => "https://api.openai.com",
    }
}

/// Configuration for a provider with the teacher's own key: one model for every tier. `base`
/// replaces the provider's address (tests: a local mock provider).
pub fn config(
    kind: &str,
    model: &str,
    key: &str,
    base: Option<&str>,
) -> Result<ProviderConfig, LlmError> {
    if !OWN_KEY_PROVIDERS.contains(&kind) {
        return Err(LlmError::Config(format!("unknown provider {kind}")));
    }
    if key.trim().is_empty() {
        return Err(LlmError::KeyRejected);
    }
    let model = if model.trim().is_empty() {
        default_model(kind)
    } else {
        model.trim()
    };
    Ok(ProviderConfig {
        kind: kind.to_string(),
        base_url: base.unwrap_or(base_url(kind)).to_string(),
        api_key: key.trim().to_string(),
        models: [model.to_string(), model.to_string(), model.to_string()],
        timeout_secs: 600,
        json_mode: if kind == "openai" {
            JsonMode::StrictSchema
        } else {
            JsonMode::ResponseFormat
        },
    })
}

/// Room for a model's hidden thinking on top of the answer's own limit (2026-12-12).
const THINKING_ROOM: u32 = 25_000;

/// `max_completion_tokens` for OpenAI. 2026-12-12: its reasoning models (GPT-5 and newer) count
/// the hidden reasoning in the limit, so our small limits (600 for questions, 3 000 for one item)
/// could end before the first word of the answer. The older chat models do not reason and refuse
/// more than they can write (GPT-4o 16 384, GPT-4.1 32 768). Only a ceiling: what is not written
/// is not paid for.
pub(crate) fn openai_limit(model: &str, asked: u32) -> u32 {
    if model.starts_with("gpt-4.1") {
        asked.min(32_768)
    } else if model.starts_with("gpt-4") || model.contains("chat") {
        asked.min(16_384)
    } else {
        asked + THINKING_ROOM
    }
}

/// `max_tokens` for Claude: the current models think (Opus 5.5 always), and that counts in the
/// limit too. Never above 64 000 unless the task itself asks for more - every Claude model on
/// offer can write that much.
pub(crate) fn anthropic_limit(asked: u32) -> u32 {
    (asked + THINKING_ROOM).min(64_000).max(asked)
}

/// Check a key: the models it can use (Anthropic and OpenAI `GET /v1/models`). A rejected key,
/// no credit or a limit come back as their own errors.
pub async fn models(kind: &str, key: &str, base: Option<&str>) -> Result<Vec<String>, LlmError> {
    let c = config(kind, "", key, base)?;
    let http = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| LlmError::Config(e.to_string()))?;
    let mut rb = http.get(format!("{}/v1/models", c.base_url));
    rb = if kind == "anthropic" {
        rb.header("x-api-key", &c.api_key)
            .header("anthropic-version", "2023-06-01")
    } else {
        rb.bearer_auth(&c.api_key)
    };
    let res = rb.send().await?;
    if !res.status().is_success() {
        return Err(crate::stream::error(res).await);
    }
    let v: Value = res.json().await?;
    Ok(model_ids(kind, &v))
}

/// Model ids worth offering for lesson writing, from a `/v1/models` answer.
fn model_ids(kind: &str, v: &Value) -> Vec<String> {
    let ids = v["data"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|m| m["id"].as_str().map(str::to_string))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if kind == "anthropic" {
        return ids;
    }
    // OpenAI lists every model of the account; keep the chat models. 2026-12-12: without those
    // that cannot do our requests - `codex` and `-pro` answer only in another API (Responses),
    // GPT-3.5 and the first GPT-4 have no strict JSON schema.
    const SKIP: [&str; 13] = [
        "codex",
        "-pro",
        "gpt-3.5",
        "gpt-4-",
        "audio",
        "realtime",
        "transcribe",
        "tts",
        "image",
        "embedding",
        "search",
        "moderation",
        "instruct",
    ];
    ids.into_iter()
        .filter(|id| {
            id.starts_with("gpt-") && id != "gpt-4" && !SKIP.iter().any(|s| id.contains(s))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_own_key_config_uses_one_model_and_strict_schema_for_openai() {
        let c = config("openai", "", "sk-test", None).expect("config");
        assert_eq!(c.base_url, "https://api.openai.com");
        assert_eq!(c.json_mode, JsonMode::StrictSchema);
        assert_eq!(c.models[0], default_model("openai"));
        let a = config(
            "anthropic",
            "claude-sonnet-5-5",
            "k",
            Some("http://127.0.0.1:9"),
        )
        .expect("config");
        assert_eq!(a.models, ["claude-sonnet-5-5"; 3].map(String::from));
        assert_eq!(a.base_url, "http://127.0.0.1:9");
    }

    #[test]
    fn test_unknown_provider_and_empty_key_are_refused() {
        assert!(matches!(
            config("gemini", "", "k", None),
            Err(LlmError::Config(_))
        ));
        assert!(matches!(
            config("anthropic", "", " ", None),
            Err(LlmError::KeyRejected)
        ));
    }

    #[test]
    fn test_openai_model_list_keeps_chat_models() {
        let v = serde_json::json!({ "data": [ { "id": "gpt-5" }, { "id": "gpt-4o-audio-preview" },
            { "id": "text-embedding-3-small" }, { "id": "gpt-5-mini" }, { "id": "dall-e-3" },
            { "id": "gpt-5-pro" }, { "id": "gpt-5-codex" }, { "id": "gpt-4" },
            { "id": "gpt-4-turbo" }, { "id": "gpt-3.5-turbo" } ] });
        assert_eq!(model_ids("openai", &v), vec!["gpt-5", "gpt-5-mini"]);
        let a = serde_json::json!({ "data": [ { "id": "claude-opus-5-5" } ] });
        assert_eq!(model_ids("anthropic", &a), vec!["claude-opus-5-5"]);
    }

    #[test]
    fn test_limits_leave_room_for_thinking_and_fit_the_model() {
        assert_eq!(super::openai_limit("gpt-5", 600), 25_600);
        assert_eq!(super::openai_limit("gpt-5-mini", 32_000), 57_000);
        assert_eq!(super::openai_limit("gpt-4o", 32_000), 16_384);
        assert_eq!(super::openai_limit("gpt-4o", 600), 600);
        assert_eq!(super::openai_limit("gpt-4.1-mini", 64_000), 32_768);
        assert_eq!(super::openai_limit("gpt-5-chat-latest", 32_000), 16_384);
        assert_eq!(super::anthropic_limit(600), 25_600);
        assert_eq!(super::anthropic_limit(64_000), 64_000);
    }
}

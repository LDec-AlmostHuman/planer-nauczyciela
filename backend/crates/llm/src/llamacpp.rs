//! llama.cpp's raw `/completion` endpoint with the request's JSON Schema (Phase 15, 2026-11-05).
//! Every JSON route of llama.cpp's chat endpoint (`response_format`, `json_schema`) adds the chat
//! template's assistant header to the grammar, which fails for Bielik v3 ("Failed to initialize
//! samplers"). Here the ChatML prompt is built by us (Bielik's template is plain ChatML; llama.cpp
//! adds the BOS token itself) and the schema is enforced while generating - required fields and
//! types included, so the pipeline's validation passes on the first attempt.

use crate::types::{Completion, LlmError, Request};
use serde_json::{Value, json};

/// ChatML prompt (system, user, open assistant turn).
pub fn chatml(system: &str, user: &str) -> String {
    format!(
        "<|im_start|>system\n{system}<|im_end|>\n<|im_start|>user\n{user}<|im_end|>\n<|im_start|>assistant\n"
    )
}

/// Request body for `/completion`.
pub fn body(req: &Request, system: &str) -> Value {
    json!({
        "prompt": chatml(system, &req.user),
        "n_predict": req.max_tokens,
        "json_schema": req.schema,
        "stop": ["<|im_end|>"],
        "cache_prompt": true,
        "stream": true
    })
}

/// Completion from a `/completion` answer.
pub fn completion(v: &Value, model: &str) -> Result<Completion, LlmError> {
    let text = v["content"]
        .as_str()
        .ok_or_else(|| LlmError::BadResponse("no content".into()))?;
    Ok(Completion {
        text: crate::json_text::extract(text).to_string(),
        input_tokens: v["tokens_evaluated"].as_u64().unwrap_or(0),
        output_tokens: v["tokens_predicted"].as_u64().unwrap_or(0),
        model: model.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::{chatml, completion};
    use serde_json::json;

    #[test]
    fn test_chatml_prompt_matches_bielik_template() {
        let p = chatml("Jesteś asystentem.", "Temat: Inwokacja");
        assert_eq!(
            p,
            "<|im_start|>system\nJesteś asystentem.<|im_end|>\n<|im_start|>user\nTemat: Inwokacja<|im_end|>\n<|im_start|>assistant\n"
        );
    }

    #[test]
    fn test_completion_reads_content_and_token_counts() {
        let v = json!({ "content": " {\"title\": \"x\"}", "tokens_evaluated": 59, "tokens_predicted": 12 });
        let c = completion(&v, "bielik").unwrap();
        assert_eq!(c.text, "{\"title\": \"x\"}");
        assert_eq!((c.input_tokens, c.output_tokens), (59, 12));
        assert!(completion(&json!({ "error": "x" }), "bielik").is_err());
    }
}

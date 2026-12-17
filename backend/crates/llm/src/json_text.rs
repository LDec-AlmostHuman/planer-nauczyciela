//! JSON out of a local model's answer (Phase 15, 2026-11-05). With llama.cpp's JSON mode off
//! (its grammar sampler fails for Bielik v3 - "Failed to initialize samplers"), the model is asked
//! for JSON by the prompt only and may wrap it in a ```json fence or add a sentence around it.
//! The pipeline then validates the object as usual.

/// How an OpenAI-compatible server is made to answer with JSON (`LLM_JSON_MODE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsonMode {
    /// `response_format: json_object` (`true`, the default; cloud and most servers).
    ResponseFormat,
    /// llama.cpp `grammar` with our own JSON grammar (`grammar`): its built-in JSON mode adds the
    /// chat template's assistant header to the grammar, which fails for Bielik v3 (Phase 15).
    /// Valid JSON, but required fields are not enforced - for servers with only the chat API
    /// (Docker Model Runner on a Mac).
    Grammar,
    /// llama.cpp raw `/completion` with the request's JSON Schema (`schema`): valid JSON with every
    /// required field (the laptop kit's llama.cpp container).
    Schema,
    /// Prompt only (`false`).
    Off,
    /// Phase 21: OpenAI's structured output - `response_format: json_schema` with `strict: true`
    /// (`json_schema`); the teacher's own OpenAI key.
    StrictSchema,
}

impl JsonMode {
    /// Parse `true` | `grammar` | `false`; anything else keeps the default.
    pub fn parse(s: &str) -> JsonMode {
        match s {
            "grammar" => JsonMode::Grammar,
            "schema" => JsonMode::Schema,
            "false" | "off" => JsonMode::Off,
            "json_schema" => JsonMode::StrictSchema,
            _ => JsonMode::ResponseFormat,
        }
    }
}

/// The schema as cloud providers take it: without array lengths (2026-11-10: our lesson parts
/// ask for an exact count, which local grammars enforce; Anthropic's structured output accepts
/// only small `minItems`, OpenAI's strict mode not all of them). The count is in the prompt
/// anyway, and the pipeline checks it. Also without a string's `maxLength` or (2026-12-10)
/// `minLength` (only for local grammars).
pub fn cloud_schema(schema: &serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    match schema {
        Value::Object(m) => Value::Object(
            m.iter()
                .filter(|(k, v)| {
                    k.as_str() != "maxItems"
                        && k.as_str() != "maxLength"
                        && k.as_str() != "minLength"
                        && !(k.as_str() == "minItems" && v.as_u64().unwrap_or(0) > 1)
                })
                .map(|(k, v)| (k.clone(), cloud_schema(v)))
                .collect(),
        ),
        Value::Array(a) => Value::Array(a.iter().map(cloud_schema).collect()),
        other => other.clone(),
    }
}

/// GBNF grammar for one JSON object (llama.cpp `grammar` field).
pub const JSON_GRAMMAR: &str = include_str!("json.gbnf");

/// The JSON object in `text`: from the first `{` to the last `}`; the text unchanged otherwise.
pub fn extract(text: &str) -> &str {
    match (text.find('{'), text.rfind('}')) {
        (Some(start), Some(end)) if end > start => &text[start..=end],
        _ => text,
    }
}

#[cfg(test)]
mod tests {
    use super::{JSON_GRAMMAR, JsonMode, cloud_schema, extract};
    use serde_json::json;

    #[test]
    fn test_cloud_schema_drops_the_lengths_of_local_grammars() {
        // Phase 22 E3: the study note's counts and section length are for Bielik's grammar.
        let s = json!({ "type": "object", "properties": {
            "sections": { "type": "array", "minItems": 6, "maxItems": 8,
                "items": { "type": "string", "minLength": 1100, "maxLength": 4000 } },
            "one": { "type": "array", "minItems": 1, "items": { "type": "string" } } } });
        let c = cloud_schema(&s);
        assert_eq!(
            c["properties"]["sections"],
            json!({ "type": "array", "items": { "type": "string" } })
        );
        assert_eq!(c["properties"]["one"]["minItems"], 1);
    }

    #[test]
    fn test_json_mode_parse() {
        assert_eq!(JsonMode::parse("true"), JsonMode::ResponseFormat);
        assert_eq!(JsonMode::parse("grammar"), JsonMode::Grammar);
        assert_eq!(JsonMode::parse("schema"), JsonMode::Schema);
        assert_eq!(JsonMode::parse("false"), JsonMode::Off);
        assert_eq!(JsonMode::parse("json_schema"), JsonMode::StrictSchema);
        assert_eq!(JsonMode::parse(""), JsonMode::ResponseFormat);
        assert!(JSON_GRAMMAR.starts_with("root ::= "));
    }

    #[test]
    fn test_plain_json_is_unchanged() {
        assert_eq!(extract(r#"{"a": 1}"#), r#"{"a": 1}"#);
    }

    #[test]
    fn test_fence_and_prose_are_removed() {
        let text = "Oto plan lekcji:\n```json\n{\"temat\": \"Inwokacja\", \"cele\": [\"x\"]}\n```\nPowodzenia!";
        assert_eq!(extract(text), r#"{"temat": "Inwokacja", "cele": ["x"]}"#);
    }

    #[test]
    fn test_text_without_object_is_returned_for_the_error_path() {
        assert_eq!(extract("brak odpowiedzi"), "brak odpowiedzi");
        assert_eq!(extract("} odwrotnie {"), "} odwrotnie {");
    }
}

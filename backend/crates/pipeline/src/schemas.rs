//! The year-plan schemas, public for the grammar test (Phase 16: every schema must convert to a
//! llama.cpp grammar for the Mac's Docker Model Runner). Studio schemas: `studio::schemas`.

use serde_json::{Value, json};

/// Unit materials.
pub fn materials() -> Value {
    crate::materials::schema()
}

/// Year outline.
pub fn outline() -> Value {
    json!({
        "type": "object", "additionalProperties": false, "required": ["summary", "units"],
        "properties": {
            "summary": { "type": "string" },
            "units": { "type": "array", "items": {
                "type": "object", "additionalProperties": false, "required": ["title", "lessons", "goals", "milestone"],
                "properties": {
                    "title": { "type": "string" },
                    "lessons": { "type": "integer" },
                    "goals": { "type": "array", "items": { "type": "string" } },
                    "milestone": { "anyOf": [ { "type": "null" }, {
                        "type": "object", "additionalProperties": false, "required": ["kind", "title"],
                        "properties": {
                            "kind": { "type": "string", "enum": ["test", "project", "mock_exam", "presentation"] },
                            "title": { "type": "string" } } } ] } } } } }
    })
}

/// Exactly `n` lessons of one part (2026-11-10): local grammars enforce the count and the timed
/// steps. `with_requirements` only when the class has no podstawa loaded.
pub fn lessons_part(n: u32, with_requirements: bool) -> Value {
    crate::lesson_steps::lessons_schema(Some(n), with_requirements)
}

/// Lessons of one unit (no podstawa: the model also tags the requirements).
pub fn lessons() -> Value {
    crate::lesson_steps::lessons_schema(None, true)
}

/// One lesson (the topic suggestion).
pub fn lesson() -> Value {
    crate::lesson_steps::lesson_schema(true)
}

use super::grammar;
use serde_json::json;

#[test]
fn test_required_fields_enums_and_nullable_types() {
    let s = json!({ "type": "object", "required": ["title", "kind"], "properties": {
        "title": { "type": "string" },
        "kind": { "type": "string", "enum": ["open", "choice"] },
        "code": { "type": ["string", "null"] },
        "tags": { "type": "array", "items": { "type": "string" } } } });
    let g = grammar(&s).unwrap();
    assert!(g.starts_with("root ::= space r"), "{g}");
    assert!(g.contains(r#""\"title\"" space ":" space string"#), "{g}");
    assert!(g.contains(r#""\"open\"" | "\"choice\"""#), "{g}");
    assert!(g.contains("string | null"), "{g}");
    // Optional properties come after the required ones and may be left out.
    assert!(g.contains(r#"( space "," space "\"code\"""#), "{g}");
}

#[test]
fn test_unknown_features_fall_back() {
    assert!(
        grammar(&json!({ "type": "object", "properties": { "a": { "type": "string" } } }))
            .is_none()
    );
    assert!(grammar(&json!({ "type": "tuple" })).is_none());
    assert!(grammar(&json!({ "oneOf": [] })).is_none());
}

#[test]
fn test_every_pipeline_schema_converts() {
    // The real schemas of the year plan and the studio (pipeline is not a dependency of llm,
    // so the shapes are rebuilt here from the same building blocks).
    let lesson = json!({ "type": "object", "additionalProperties": false,
        "required": ["topic", "requirements"],
        "properties": { "topic": { "type": "string" }, "requirements": { "type": "array", "items": {
            "type": "object", "required": ["code", "stage"], "properties": {
                "code": { "type": ["string", "null"] },
                "stage": { "type": "string", "enum": ["introduce", "practice", "check"] } } } },
            "milestone": { "anyOf": [ { "type": "null" }, { "type": "object", "required": ["title"],
                "properties": { "title": { "type": "string" } } } ] } } });
    let g = grammar(&lesson).unwrap();
    assert!(
        g.contains(r#""\"introduce\"""#) && g.contains("null | r"),
        "{g}"
    );
}

#[test]
fn test_array_lengths() {
    // 2026-11-10: a part of 4 lessons must hold exactly 4.
    let exact = grammar(&json!({ "type": "object", "required": ["lessons"], "properties": {
        "lessons": { "type": "array", "minItems": 4, "maxItems": 4, "items": { "type": "string" } } } }))
    .unwrap();
    assert!(
        exact.contains(r#""[" space string ( space "," space string ){3,3} space "]""#),
        "{exact}"
    );
    let open = grammar(&json!({ "type": "array", "items": { "type": "string" } })).unwrap();
    assert!(
        open.contains(r#"( string ( space "," space string )* )?"#),
        "{open}"
    );
    let at_least =
        grammar(&json!({ "type": "array", "minItems": 2, "items": { "type": "string" } })).unwrap();
    assert!(at_least.contains("){1,}"), "{at_least}");
    assert!(
        grammar(
            &json!({ "type": "array", "minItems": 3, "maxItems": 2, "items": { "type": "string" } })
        )
        .is_none()
    );
}

#[test]
fn test_string_lengths() {
    // 2026-11-10: maxLength (a short reason); 2026-12-10: minLength (a study note's section).
    let g = |s: serde_json::Value| grammar(&s).unwrap();
    let max = g(json!({ "type": "string", "maxLength": 80 }));
    assert!(max.contains(r#""\"" char{0,80} "\"""#), "{max}");
    let min = g(json!({ "type": "string", "minLength": 1100 }));
    assert!(min.contains(r#""\"" char{1100,} "\"""#), "{min}");
    assert!(g(json!({ "type": "string", "minLength": 5, "maxLength": 9 })).contains("char{5,9}"));
    assert!(grammar(&json!({ "type": "string", "minLength": 9, "maxLength": 5 })).is_none());
}

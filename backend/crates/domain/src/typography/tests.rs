//! Shared cases in `data/typography-cases.json` - the frontend test reads the same file, so the
//! Rust and TypeScript rules cannot drift apart.

use super::{polish, polish_json};
use serde_json::{Value, json};

const CASES: &str = include_str!("../../../../../data/typography-cases.json");

#[test]
fn test_shared_cases() {
    let cases: Vec<(String, String)> = serde_json::from_str(CASES).expect("cases parse");
    assert!(cases.len() > 10);
    for (input, expected) in cases {
        assert_eq!(polish(&input), expected, "input: {input:?}");
    }
}

#[test]
fn test_polish_is_idempotent() {
    let once = polish("i w domu - 45 min, nr 5");
    assert_eq!(polish(&once), once);
}

#[test]
fn test_polish_json_changes_only_strings() {
    let mut v = json!({ "topic": "Lekcja w klasie", "seq": 3, "items": ["a to", null, true] });
    polish_json(&mut v);
    assert_eq!(v["topic"], Value::from("Lekcja w\u{a0}klasie"));
    assert_eq!(v["seq"], json!(3));
    assert_eq!(v["items"], json!(["a\u{a0}to", null, true]));
}

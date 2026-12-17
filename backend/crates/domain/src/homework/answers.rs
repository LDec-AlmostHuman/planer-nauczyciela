//! Phase 23 Stage 2, step H4: a pupil's answers as Planer keeps them - `{"1": "text", "2": 1}`,
//! one per task number: an option's index for a choice, text for the rest (examples take none).
//! Anything else the browser sends is dropped, so a hand-in holds only answers to its tasks.

use super::task::Task;
use serde_json::{Map, Value};

/// Longest answer to one task, in characters.
pub const MAX_ANSWER: usize = 10_000;

/// The answers kept from what was sent: known task numbers only, a choice's option in range,
/// text cut to `MAX_ANSWER`; empty text is left out.
pub fn clean(tasks: &[Task], sent: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    let Some(sent) = sent.as_object() else {
        return out;
    };
    for t in tasks.iter().filter(|t| t.kind != "example") {
        let k = t.n.to_string();
        let Some(v) = sent.get(&k) else { continue };
        let kept = if t.kind == "choice" {
            v.as_u64()
                .filter(|i| (*i as usize) < t.options.len())
                .map(Value::from)
        } else {
            v.as_str()
                .map(|s| s.chars().take(MAX_ANSWER).collect::<String>())
                .filter(|s| !s.trim().is_empty())
                .map(Value::from)
        };
        if let Some(kept) = kept {
            out.insert(k, kept);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn task(n: u16, kind: &str, options: usize) -> Task {
        Task {
            n,
            kind: kind.into(),
            text: "t".into(),
            options: (0..options).map(|i| i.to_string()).collect(),
            points: 1,
            steps: Vec::new(),
            hints: Vec::new(),
        }
    }

    #[test]
    fn test_only_answers_to_the_tasks_are_kept() {
        let tasks = [
            task(1, "example", 0),
            task(2, "choice", 3),
            task(3, "open", 0),
            task(4, "calc", 0),
        ];
        let sent =
            json!({ "1": "x", "2": 2, "3": "  ", "4": "12,5", "9": "?", "extra": { "a": 1 } });
        assert_eq!(
            Value::Object(clean(&tasks, &sent)),
            json!({ "2": 2, "4": "12,5" })
        );
        assert!(clean(&tasks, &json!({ "2": 3, "3": 7, "4": ["1"] })).is_empty());
        assert!(clean(&tasks, &json!("not an object")).is_empty());
        let long = clean(&tasks, &json!({ "3": "ą".repeat(MAX_ANSWER + 5) }));
        assert_eq!(long["3"].as_str().unwrap().chars().count(), MAX_ANSWER);
    }
}

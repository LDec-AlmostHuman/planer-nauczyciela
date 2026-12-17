//! Quiz checks: answers, choice options and answers, fairness of groups A and B, grading rule.
//! Phase 21: the same for the test (sprawdzian), whose scale is checked with its shape.

use super::checks::{Check, check, s};
use super::choice;
use super::groups;
use super::items::items;
use serde_json::{Value, json};

/// Answers, choice options, fairness of groups A and B, grading rule (quiz only), for the quiz
/// or the test (`kind`).
pub fn run(kind: &str, q: &Value, out: &mut Vec<Check>) {
    for (path, x) in items(kind, q) {
        if s(x, "answer").is_empty() {
            out.push(check(
                "error",
                "answer_missing",
                Some(kind),
                Some(&path),
                json!({}),
            ));
        }
        if s(x, "kind") == "choice" {
            // Phase 27: the same rule the assistant's answers are repaired with (`choice`).
            let options = choice::options(x);
            let code = if options.len() < 2 {
                Some(("error", "choice_options"))
            } else if choice::broken(x) {
                Some(("warning", "choice_answer"))
            } else {
                None
            };
            if let Some((level, code)) = code {
                out.push(check(level, code, Some(kind), Some(&path), json!({})));
            }
        }
    }
    let groups: Vec<(String, u64, usize)> = q
        .get("variants")
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |a| {
            a.iter()
                .map(|v| {
                    let qs = v
                        .get("questions")
                        .and_then(Value::as_array)
                        .map_or(&[][..], Vec::as_slice);
                    (
                        s(v, "name"),
                        qs.iter()
                            .map(|x| x.get("points").and_then(Value::as_u64).unwrap_or(0))
                            .sum(),
                        qs.len(),
                    )
                })
                .collect()
        });
    if let [a, b, ..] = groups.as_slice() {
        if a.1 != b.1 {
            out.push(check(
                "warning",
                "quiz_points_unequal",
                Some(kind),
                None,
                json!({ "a": a.1, "b": b.1 }),
            ));
        }
        if a.2 != b.2 {
            out.push(check(
                "warning",
                "quiz_questions_unequal",
                Some(kind),
                None,
                json!({ "a": a.2, "b": b.2 }),
            ));
        }
    }
    // 2026-12-15: group B with group A's questions is no second group.
    let repeated = groups::repeated(kind, q).len();
    if groups.len() > 1 && repeated > 0 {
        out.push(check(
            "warning",
            "quiz_groups_same",
            Some(kind),
            None,
            json!({ "count": repeated }),
        ));
    }
    if kind == "quiz" && s(q, "grading").is_empty() {
        out.push(check(
            "warning",
            "grading_missing",
            Some(kind),
            None,
            json!({}),
        ));
    }
}

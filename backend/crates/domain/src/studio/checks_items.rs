//! Item-level checks: empty items, broken refs, arithmetic, missing answers, dense slides and
//! the vademecum length (two pages).

use super::checks::{Check, check, s};
use super::checks_calc::calc_errors;
use super::items::{items, refs, split_ref, text};
use serde_json::{Value, json};

/// Checks over every item of every material.
pub fn run(materials: &[(String, Value)], out: &mut Vec<Check>) {
    let get = |k: &str| materials.iter().find(|(kind, _)| kind == k).map(|(_, c)| c);
    for (kind, content) in materials {
        for (path, item) in items(kind, content) {
            let main = match kind.as_str() {
                "scenario" => s(item, "teacher"),
                "presentation" => s(item, "title"),
                "worksheet" | "adapted" => s(item, "instruction"),
                "examples" => s(item, "situation"),
                "vademecum" => s(item, "explanation"),
                "animation" => s(item, "narration"),
                "note" => s(item, "title"),
                // quiz and test questions, exit ticket prompts
                _ => s(item, "text"),
            };
            if main.is_empty() {
                out.push(check(
                    "error",
                    "empty_item",
                    Some(kind),
                    Some(&path),
                    json!({}),
                ));
            }
            for r in refs(item) {
                let ok = split_ref(&r)
                    .is_some_and(|(k, p)| get(k).is_some_and(|c| c.pointer(&p).is_some()));
                if !ok {
                    out.push(check(
                        "warning",
                        "ref_broken",
                        Some(kind),
                        Some(&path),
                        json!({ "ref": r }),
                    ));
                }
            }
            for (expr, expected) in calc_errors(&text(item)) {
                out.push(check(
                    "error",
                    "calc_error",
                    Some(kind),
                    Some(&path),
                    json!({ "expr": expr, "expected": expected }),
                ));
            }
        }
    }
    if let Some(ws) = get("worksheet") {
        for (path, t) in items("worksheet", ws) {
            if s(t, "kind") != "worked" && s(t, "answer").is_empty() {
                out.push(check(
                    "error",
                    "answer_missing",
                    Some("worksheet"),
                    Some(&path),
                    json!({}),
                ));
            }
        }
    }
    if let Some(p) = get("presentation") {
        for (path, slide) in items("presentation", p) {
            let n = slide
                .get("bullets")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            if n > 6 {
                out.push(check(
                    "warning",
                    "slide_dense",
                    Some("presentation"),
                    Some(&path),
                    json!({ "count": n }),
                ));
            }
        }
    }
    if let Some(v) = get("vademecum") {
        let chars = text(v).chars().count();
        if chars > 7000 {
            out.push(check(
                "warning",
                "vademecum_long",
                Some("vademecum"),
                None,
                json!({ "chars": chars }),
            ));
        }
    }
}

//! Pre-share checks of a lesson pack (deterministic): timing, completeness, answers and options,
//! fairness of quiz groups, simple arithmetic, density and length, links and open impacts.

use super::kinds::{MATERIAL_KINDS, is_generated};
use super::materials_more::KEY_SOURCES;
use super::proposal::Proposal;
use super::styles::Styles;
use serde::Serialize;
use serde_json::{Value, json};

/// One finding.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Check {
    /// error | warning
    pub level: &'static str,
    /// Stable code (translated in the UI).
    pub code: &'static str,
    /// Material kind.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Item pointer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Values for the message.
    pub params: Value,
}

pub(super) fn check(
    level: &'static str,
    code: &'static str,
    kind: Option<&str>,
    path: Option<&str>,
    params: Value,
) -> Check {
    Check {
        level,
        code,
        kind: kind.map(str::to_string),
        path: path.map(str::to_string),
        params,
    }
}

pub(super) fn s(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn minutes(list: Option<&Value>) -> u64 {
    list.and_then(Value::as_array).map_or(0, |a| {
        a.iter()
            .map(|x| x.get("minutes").and_then(Value::as_u64).unwrap_or(0))
            .sum()
    })
}

/// Run every check. `materials` are (kind, content); `open_impacts` is the number left;
/// `styles` are the lesson's wzory (Phase 22: the full study note's length is checked).
pub fn run(
    duration: u16,
    proposal: &Proposal,
    materials: &[(String, Value)],
    open_impacts: usize,
    styles: &Styles,
) -> Vec<Check> {
    let mut out = Vec::new();
    let expected = u64::from(duration);
    let actual: u64 = proposal.phases.iter().map(|p| u64::from(p.minutes)).sum();
    if actual != expected {
        out.push(check(
            "error",
            "timing_proposal",
            None,
            None,
            json!({ "expected": expected, "actual": actual }),
        ));
    }
    let get = |k: &str| materials.iter().find(|(kind, _)| kind == k).map(|(_, c)| c);
    let scope: Vec<&str> = if proposal.pack_scope.is_empty() {
        MATERIAL_KINDS.to_vec()
    } else {
        proposal.pack_scope.iter().map(String::as_str).collect()
    };
    // Phase 21: the answer key is built from the others, never missing on its own.
    for k in scope.iter().filter(|k| is_generated(k)) {
        if get(k).is_none() {
            out.push(check(
                "error",
                "material_missing",
                Some(k),
                None,
                json!({ "kind": k }),
            ));
        }
    }
    // An answer key with nothing to take the answers from would be an empty file.
    if scope.contains(&"answer_key") && !KEY_SOURCES.iter().any(|k| scope.contains(k)) {
        out.push(check(
            "warning",
            "answer_key_empty",
            Some("answer_key"),
            None,
            json!({}),
        ));
    }
    if let Some(sc) = get("scenario") {
        let m = minutes(sc.get("steps"));
        if m != expected {
            out.push(check(
                "warning",
                "timing_scenario",
                Some("scenario"),
                None,
                json!({ "expected": expected, "actual": m }),
            ));
        }
    }
    super::checks_items::run(materials, &mut out);
    super::checks_pack::run(
        duration,
        proposal.work_minutes(),
        materials,
        styles,
        &mut out,
    );
    // Phase 21: the test has the quiz's checks; any material where pupils answer checks the
    // requirements.
    for k in ["quiz", "test"] {
        if let Some(q) = get(k) {
            super::checks_quiz::run(k, q, &mut out);
        }
    }
    if let Some(sh) = get("spreadsheet") {
        super::checks_sheet::run(sh, &mut out);
    }
    let checked = [
        "quiz",
        "test",
        "worksheet",
        "exit_ticket",
        "examples",
        "adapted",
    ]
    .iter()
    .any(|k| get(k).is_some());
    if !checked && !proposal.requirements.is_empty() {
        out.push(check(
            "warning",
            "requirement_unchecked",
            None,
            None,
            json!({}),
        ));
    }
    if open_impacts > 0 {
        out.push(check(
            "warning",
            "open_impacts",
            None,
            None,
            json!({ "count": open_impacts }),
        ));
    }
    for w in &proposal.warnings {
        out.push(check(
            "warning",
            "source_gap",
            None,
            None,
            json!({ "text": w }),
        ));
    }
    out
}

#[cfg(test)]
#[path = "checks_tests.rs"]
mod tests;

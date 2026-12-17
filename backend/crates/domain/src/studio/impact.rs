//! Consequences of an edit: which other items should be checked after a material changed.
//! Two signals - explicit links (`refs`) and changed values (a number or name that disappeared
//! from the edited item and still appears elsewhere, e.g. 1000 -> 1500 in a task, its key, a
//! slide and the scenario example).

use super::items::{items, make_ref, refs, split_ref, text};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// An item addressed by material kind and pointer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemRef {
    /// Material kind.
    pub kind: String,
    /// JSON pointer inside the material.
    pub path: String,
}

/// A place that may need a correction after an edit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Impact {
    /// Stable id (source + target + token).
    pub id: String,
    /// Edited item.
    pub source: ItemRef,
    /// Item to check.
    pub target: ItemRef,
    /// linked | value
    pub reason: String,
    /// Old value that still appears in the target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// New value in the edited item (when the change is a clear one-to-one replacement).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replacement: Option<String>,
}

/// URL-safe id that stays the same across releases (FNV-1a, 64 bit, hex).
fn stable_id(key: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in key.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

fn tokens(s: &str) -> BTreeSet<String> {
    static R: OnceLock<Regex> = OnceLock::new();
    // Numbers (with decimals) and capitalised words of 3+ letters (names, places, terms).
    let re =
        R.get_or_init(|| Regex::new(r"\d+(?:[.,]\d+)?|\p{Lu}\p{Ll}{2,}").expect("valid regex"));
    re.find_iter(s).map(|m| m.as_str().to_string()).collect()
}

fn contains_token(hay: &str, token: &str) -> bool {
    hay.match_indices(token).any(|(i, _)| {
        let before = hay[..i].chars().next_back();
        let after = hay[i + token.len()..].chars().next();
        let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
        edge(before) && edge(after)
    })
}

/// Impacts of changing material `kind` from `old` to `new`, against all materials of the design
/// (`all` holds the current, unchanged content of every material, including `kind`).
pub fn detect(kind: &str, old: &Value, new: &Value, all: &[(String, Value)]) -> Vec<Impact> {
    let mut out: Vec<Impact> = Vec::new();
    let mut push = |source: &str,
                    target: (String, String),
                    reason: &str,
                    token: Option<String>,
                    replacement: Option<String>| {
        if target.0 == kind && target.1 == source {
            return;
        }
        if out.iter().any(|i| {
            i.source.path == source && i.target.kind == target.0 && i.target.path == target.1
        }) {
            return;
        }
        let id = stable_id(&format!(
            "{kind}{source}>{}{}#{}",
            target.0,
            target.1,
            token.clone().unwrap_or_default()
        ));
        out.push(Impact {
            id,
            source: ItemRef {
                kind: kind.to_string(),
                path: source.to_string(),
            },
            target: ItemRef {
                kind: target.0,
                path: target.1,
            },
            reason: reason.to_string(),
            token,
            replacement,
        });
    };
    let new_items = items(kind, new);
    for (path, old_item) in items(kind, old) {
        let Some((_, new_item)) = new_items.iter().find(|(p, _)| *p == path) else {
            continue;
        };
        if *new_item == old_item {
            continue;
        }
        let me = make_ref(kind, &path);
        for (k, content) in all {
            for (p, item) in items(k, content) {
                if refs(item).contains(&me) {
                    push(&path, (k.clone(), p), "linked", None, None);
                }
            }
        }
        for r in refs(old_item) {
            if let Some((k, p)) = split_ref(&r) {
                push(&path, (k.to_string(), p), "linked", None, None);
            }
        }
        let (before, after) = (tokens(&text(old_item)), tokens(&text(new_item)));
        let removed: Vec<&String> = before.difference(&after).collect();
        let added: Vec<&String> = after.difference(&before).collect();
        let replacement = (removed.len() == 1 && added.len() == 1).then(|| added[0].clone());
        for token in removed {
            for (k, content) in all {
                let current = if k == kind { new } else { content };
                for (p, item) in items(k, current) {
                    if contains_token(&text(item), token) {
                        push(
                            &path,
                            (k.clone(), p),
                            "value",
                            Some(token.clone()),
                            replacement.clone(),
                        );
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "impact_tests.rs"]
mod tests;

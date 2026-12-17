//! Requirement map: which lessons introduce, practise and check each requirement, which of those
//! lessons already took place, and the gaps (introduced but never practised or checked).

use super::{LessonRequirement, STAGES};
use serde::Serialize;
use std::collections::BTreeMap;

/// Lesson facts the map needs.
pub struct MapLesson<'a> {
    /// Lesson number.
    pub seq: i32,
    /// Lesson took place.
    pub done: bool,
    /// Tags.
    pub requirements: &'a [LessonRequirement],
}

/// One requirement row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MapItem {
    /// Grouping key (code, or text without a code).
    pub key: String,
    /// Code.
    pub code: Option<String>,
    /// Text (official text when the code is in the loaded podstawa).
    pub text: String,
    /// The code exists in the loaded podstawa document.
    pub official: bool,
    /// Lessons introducing it.
    pub introduce: Vec<i32>,
    /// Lessons practising it.
    pub practice: Vec<i32>,
    /// Lessons checking it.
    pub check: Vec<i32>,
    /// Stage already done in at least one lesson that took place.
    pub done: BTreeMap<&'static str, bool>,
}

/// Missing stages of a requirement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Gap {
    /// Key of the item.
    pub key: String,
    /// Missing stages (practice, check).
    pub missing: Vec<&'static str>,
}

/// The map with gaps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RequirementMap {
    /// Items in the order of first appearance.
    pub items: Vec<MapItem>,
    /// Gaps.
    pub gaps: Vec<Gap>,
}

/// Build the map. `official` returns the official text for a code from the loaded podstawa.
pub fn build(lessons: &[MapLesson], official: &dyn Fn(&str) -> Option<String>) -> RequirementMap {
    let mut items: Vec<MapItem> = Vec::new();
    for l in lessons {
        for r in l.requirements {
            let key = r
                .code
                .clone()
                .unwrap_or_else(|| r.text.trim().to_lowercase());
            let pos = match items.iter().position(|i| i.key == key) {
                Some(p) => p,
                None => {
                    let off = r.code.as_deref().and_then(official);
                    items.push(MapItem {
                        key: key.clone(),
                        code: r.code.clone(),
                        text: off.clone().unwrap_or_else(|| r.text.trim().to_string()),
                        official: off.is_some(),
                        introduce: vec![],
                        practice: vec![],
                        check: vec![],
                        done: STAGES.iter().map(|s| (*s, false)).collect(),
                    });
                    items.len() - 1
                }
            };
            let item = &mut items[pos];
            let (list, stage) = match r.stage.as_str() {
                "introduce" => (&mut item.introduce, "introduce"),
                "practice" => (&mut item.practice, "practice"),
                _ => (&mut item.check, "check"),
            };
            if !list.contains(&l.seq) {
                list.push(l.seq);
            }
            if l.done {
                item.done.insert(stage, true);
            }
        }
    }
    let gaps = items
        .iter()
        .filter_map(|i| {
            let mut missing = Vec::new();
            if i.practice.is_empty() {
                missing.push("practice");
            }
            if i.check.is_empty() {
                missing.push("check");
            }
            (!missing.is_empty()).then(|| Gap {
                key: i.key.clone(),
                missing,
            })
        })
        .collect();
    RequirementMap { items, gaps }
}

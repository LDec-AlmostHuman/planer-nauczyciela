//! Addressable items of a material (JSON pointers), refs between materials and the merge that
//! keeps teacher-locked items when a material is generated again (Phase 09).

use serde_json::Value;

/// Generation order (Phase 21: from the registry of kinds).
pub use super::kinds::GENERATION_ORDER;

fn list<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

/// Every item of a material as (pointer, item).
pub fn items<'a>(kind: &str, content: &'a Value) -> Vec<(String, &'a Value)> {
    let flat = |key: &str| {
        list(content, key)
            .iter()
            .enumerate()
            .map(|(i, x)| (format!("/{key}/{i}"), x))
            .collect::<Vec<_>>()
    };
    // Phase 21: where the items are comes from the registry of kinds.
    match super::kinds::kind_of(kind).map(|k| k.items) {
        Some(("", _)) | None => vec![],
        Some((key, "")) => flat(key),
        Some((outer, inner)) => nested(content, outer, inner),
    }
}

fn nested<'a>(content: &'a Value, outer: &str, inner: &str) -> Vec<(String, &'a Value)> {
    let mut out = Vec::new();
    for (o, group) in list(content, outer).iter().enumerate() {
        for (i, x) in list(group, inner).iter().enumerate() {
            out.push((format!("/{outer}/{o}/{inner}/{i}"), x));
        }
    }
    out
}

/// True when `pointer` addresses an existing item of the material.
pub fn is_item(kind: &str, content: &Value, pointer: &str) -> bool {
    items(kind, content).iter().any(|(p, _)| p == pointer)
}

/// All text of an item (string leaves joined by newlines) - used for impacts and checks.
pub fn text(v: &Value) -> String {
    let mut out = Vec::new();
    collect(v, &mut out);
    out.join("\n")
}

fn collect<'a>(v: &'a Value, out: &mut Vec<&'a str>) {
    match v {
        Value::String(s) => out.push(s),
        Value::Array(a) => a.iter().for_each(|x| collect(x, out)),
        Value::Object(o) => o
            .iter()
            .filter(|(k, _)| k.as_str() != "refs" && k.as_str() != "kind")
            .for_each(|(_, x)| collect(x, out)),
        _ => {}
    }
}

/// Split a ref `worksheet/tasks/1` into (`worksheet`, `/tasks/1`).
pub fn split_ref(r: &str) -> Option<(&str, String)> {
    let (kind, rest) = r.split_once('/')?;
    Some((kind, format!("/{rest}")))
}

/// Ref of an item.
pub fn make_ref(kind: &str, pointer: &str) -> String {
    format!("{kind}{pointer}")
}

/// Refs of an item (scenario steps and slides only).
pub fn refs(item: &Value) -> Vec<String> {
    item.get("refs")
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
}

/// Keep teacher-locked items of `old` in `new` at the same pointer (appended when the new
/// content is shorter). Returns the merged content.
pub fn merge_locked(old: &Value, new: &Value, locked: &[String]) -> Value {
    let mut out = new.clone();
    for p in locked {
        let Some(item) = old.pointer(p) else { continue };
        if let Some(slot) = out.pointer_mut(p) {
            *slot = item.clone();
        } else if let Some((parent, _)) = p.rsplit_once('/')
            && let Some(Value::Array(a)) = out.pointer_mut(parent)
        {
            a.push(item.clone());
        }
    }
    out
}

/// Drop refs that do not resolve to an item of the given materials.
pub fn prune_refs(content: &mut Value, resolves: &dyn Fn(&str) -> bool) {
    for key in ["steps", "slides"] {
        if let Some(Value::Array(list)) = content.get_mut(key) {
            for item in list {
                if let Some(Value::Array(r)) = item.get_mut("refs") {
                    r.retain(|x| x.as_str().is_some_and(resolves));
                }
            }
        }
    }
}

/// Phase 27: put `item` right after the one at `path` ("/slides/3") in a flat list. `None` when
/// there is no such item.
pub fn insert_after(content: &Value, path: &str, item: &Value) -> Option<Value> {
    let (list, i) = split_path(path)?;
    let mut out = content.clone();
    let a = out.pointer_mut(list)?.as_array_mut()?;
    if i >= a.len() {
        return None;
    }
    a.insert(i + 1, item.clone());
    Some(out)
}

/// Phase 27: where the item at `pointer` is after one was inserted behind `path`.
pub fn moved(pointer: &str, path: &str) -> String {
    match (split_path(pointer), split_path(path)) {
        (Some((l, i)), Some((list, at))) if l == list && i > at => format!("{l}/{}", i + 1),
        _ => pointer.to_string(),
    }
}

/// Phase 27: the refs of `content` to items of `kind` behind the inserted one, moved on by one.
/// Returns whether any changed.
pub fn move_refs(content: &mut Value, kind: &str, path: &str) -> bool {
    let mut changed = false;
    for key in ["steps", "slides"] {
        let Some(Value::Array(list)) = content.get_mut(key) else {
            continue;
        };
        for item in list {
            let Some(Value::Array(refs)) = item.get_mut("refs") else {
                continue;
            };
            for r in refs {
                let new = r.as_str().and_then(|x| {
                    let (k, p) = split_ref(x)?;
                    let to = moved(&p, path);
                    (k == kind && to != p).then(|| make_ref(kind, &to))
                });
                if let Some(new) = new {
                    *r = Value::String(new);
                    changed = true;
                }
            }
        }
    }
    changed
}

/// "/slides/3" as ("/slides", 3).
fn split_path(p: &str) -> Option<(&str, usize)> {
    let (list, i) = p.rsplit_once('/')?;
    Some((list, i.parse().ok()?))
}

#[cfg(test)]
mod split_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_a_slide_put_after_another_moves_the_later_links() {
        let deck = json!({ "slides": [{ "title": "1" }, { "title": "2" }, { "title": "3" }] });
        let out = insert_after(&deck, "/slides/1", &json!({ "title": "2b" })).unwrap();
        let titles: Vec<&str> = out["slides"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["title"].as_str().unwrap())
            .collect();
        assert_eq!(titles, ["1", "2", "2b", "3"]);
        assert!(insert_after(&deck, "/slides/7", &json!({})).is_none());
        let mut scenario = json!({ "steps": [{ "refs": [
            "presentation/slides/1", "presentation/slides/2", "worksheet/tasks/2"] }] });
        assert!(move_refs(&mut scenario, "presentation", "/slides/1"));
        assert_eq!(
            scenario["steps"][0]["refs"],
            json!([
                "presentation/slides/1",
                "presentation/slides/3",
                "worksheet/tasks/2"
            ])
        );
        assert!(!move_refs(&mut scenario, "presentation", "/slides/5"));
        assert_eq!(moved("/slides/2", "/slides/1"), "/slides/3");
        assert_eq!(moved("/slides/1", "/slides/1"), "/slides/1");
    }
}

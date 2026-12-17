//! Phase 22 (the pilot teacher's prototype): checks of what his pack added - the worksheet's
//! parts A/B/C with minutes and points, the case study's and the adapted version's answers, and
//! the length of the full study note ("Teoria", 1000-1400 words).

use super::checks::{Check, check, s};
use super::items::items;
use super::styles::Styles;
use serde_json::{Value, json};

/// Fewer words than this in a full study note is a short note (his band is 1000-1400).
pub const NOTE_WORDS_MIN: usize = 500;
/// More words than this does not fit a lesson's reading any more.
pub const NOTE_WORDS_MAX: usize = 2200;

/// More minutes than this in part C is too much for one homework (2026-12-15: Bielik gave 90).
pub const HOME_MINUTES_MAX: u64 = 45;

fn list<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

/// Every Phase 22 check over the pack's materials.
/// `work` is the proposal's time for the pupils' own work (`Proposal::work_minutes`).
pub fn run(
    duration: u16,
    work: u16,
    materials: &[(String, Value)],
    styles: &Styles,
    out: &mut Vec<Check>,
) {
    let get = |k: &str| materials.iter().find(|(kind, _)| kind == k).map(|(_, c)| c);
    if let Some(w) = get("worksheet") {
        worksheet(duration, work, w, out);
    }
    if let Some(e) = get("examples") {
        for (i, q) in list(list_obj(e, "case_study"), "questions")
            .iter()
            .enumerate()
        {
            if s(q, "answer").is_empty() {
                out.push(check(
                    "error",
                    "case_answer_missing",
                    Some("examples"),
                    None,
                    json!({ "n": i + 1 }),
                ));
            }
        }
    }
    if let Some(a) = get("adapted") {
        for (path, t) in items("adapted", a) {
            if s(t, "kind") != "worked" && s(t, "answer").is_empty() {
                out.push(check(
                    "error",
                    "answer_missing",
                    Some("adapted"),
                    Some(&path),
                    json!({}),
                ));
            }
        }
    }
    if let Some(n) = get("note") {
        let full = styles
            .get("note")
            .is_none_or(|st| st.preset.is_empty() || st.preset == "standard");
        if full {
            note_length(n, out);
        }
    }
}

fn list_obj<'a>(v: &'a Value, key: &str) -> &'a Value {
    v.get(key).unwrap_or(&Value::Null)
}

/// Parts A and B present, points on every task of a part, and parts A and B within the lesson
/// (part C may be homework).
fn worksheet(duration: u16, work: u16, w: &Value, out: &mut Vec<Check>) {
    let tasks = items("worksheet", w);
    let parted: Vec<_> = tasks
        .iter()
        .filter(|(_, t)| !s(t, "part").is_empty())
        .collect();
    if parted.is_empty() {
        return;
    }
    let has = |p: &str| parted.iter().any(|(_, t)| s(t, "part") == p);
    if !has("A") || !has("B") {
        out.push(check(
            "warning",
            "worksheet_parts",
            Some("worksheet"),
            None,
            json!({}),
        ));
    }
    for (path, t) in &parted {
        if t.get("points").and_then(Value::as_u64).unwrap_or(0) == 0 {
            out.push(check(
                "warning",
                "worksheet_points",
                Some("worksheet"),
                Some(path),
                json!({}),
            ));
        }
    }
    let minutes = |home: bool| -> u64 {
        parted
            .iter()
            .filter(|(_, t)| (s(t, "part") == "C") == home)
            .map(|(_, t)| t.get("minutes").and_then(Value::as_u64).unwrap_or(0))
            .sum()
    };
    let (in_lesson, at_home) = (minutes(false), minutes(true));
    let mut time = |code: &'static str, params: Value| {
        out.push(check("warning", code, Some("worksheet"), None, params));
    };
    if in_lesson > u64::from(duration) {
        time(
            "worksheet_time",
            json!({ "minutes": in_lesson, "duration": duration }),
        );
    } else if work > 0 && in_lesson > u64::from(work) {
        time(
            "worksheet_work_time",
            json!({ "minutes": in_lesson, "work": work }),
        );
    }
    if at_home > HOME_MINUTES_MAX {
        time("worksheet_home_time", json!({ "minutes": at_home }));
    }
}

/// Words of the note's text and points (the glossary and "Zapamiętaj" not counted).
pub fn note_words(n: &Value) -> usize {
    list(n, "sections")
        .iter()
        .map(|sec| {
            let text = s(sec, "text");
            let points: usize = list(sec, "points")
                .iter()
                .filter_map(Value::as_str)
                .map(|p| p.split_whitespace().count())
                .sum();
            text.split_whitespace().count() + points
        })
        .sum()
}

fn note_length(n: &Value, out: &mut Vec<Check>) {
    let words = note_words(n);
    let code = if words < NOTE_WORDS_MIN {
        "note_short"
    } else if words > NOTE_WORDS_MAX {
        "note_long"
    } else {
        return;
    };
    out.push(check(
        "warning",
        code,
        Some("note"),
        None,
        json!({ "words": words }),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio::styles::MaterialStyle;

    fn codes(materials: &[(String, Value)], styles: &Styles) -> Vec<&'static str> {
        let mut out = Vec::new();
        run(45, 30, materials, styles, &mut out);
        out.iter().map(|c| c.code).collect()
    }

    #[test]
    fn test_worksheet_parts_points_and_time() {
        let task = |part: &str, minutes: u16, points: u8| {
            json!({ "kind": "independent", "instruction": "Zadanie", "answer": "x",
                "part": part, "minutes": minutes, "points": points })
        };
        let ok = json!({ "title": "K", "tasks": [task("A", 10, 2), task("B", 20, 4), task("C", 30, 6)] });
        assert!(codes(&[("worksheet".into(), ok)], &Styles::new()).is_empty());
        let bad = json!({ "title": "K", "tasks": [task("A", 30, 0), task("A", 20, 2)] });
        let c = codes(&[("worksheet".into(), bad)], &Styles::new());
        assert_eq!(c, ["worksheet_parts", "worksheet_points", "worksheet_time"]);
        // 2026-12-15: more than the lesson's time for work, and a homework of an hour and a half.
        let long = json!({ "title": "K", "tasks": [task("A", 15, 2), task("B", 20, 4), task("C", 45, 5), task("C", 45, 5)] });
        let c = codes(&[("worksheet".into(), long)], &Styles::new());
        assert_eq!(c, ["worksheet_work_time", "worksheet_home_time"]);
        // An older worksheet without parts is not checked for them.
        let old = json!({ "title": "K", "tasks": [{ "kind": "guided", "instruction": "Z", "answer": "x" }] });
        assert!(codes(&[("worksheet".into(), old)], &Styles::new()).is_empty());
    }

    #[test]
    fn test_answers_of_case_study_and_adapted_tasks() {
        let ex = json!({ "title": "P", "examples": [], "case_study": { "title": "S", "description": "D",
            "questions": [{ "text": "Q1", "answer": "A" }, { "text": "Q2", "answer": " " }] } });
        let ad = json!({ "title": "W", "sections": [], "steps": [],
            "tasks": [{ "kind": "guided", "instruction": "Z", "answer": "" }] });
        let mut out = Vec::new();
        run(
            45,
            30,
            &[("examples".into(), ex), ("adapted".into(), ad)],
            &Styles::new(),
            &mut out,
        );
        assert_eq!(out[0].code, "case_answer_missing");
        assert_eq!(out[0].params["n"], 2);
        assert_eq!(out[1].code, "answer_missing");
        assert_eq!(out[1].path.as_deref(), Some("/tasks/0"));
    }

    #[test]
    fn test_note_length_only_for_the_full_note() {
        let short = json!({ "title": "N", "sections": [{ "title": "T", "text": "Krótko.", "points": ["a b"] }] });
        let pack = [("note".to_string(), short)];
        assert_eq!(codes(&pack, &Styles::new()), ["note_short"]);
        let page = Styles::from([(
            "note".to_string(),
            MaterialStyle {
                preset: "page".into(),
                note: String::new(),
            },
        )]);
        assert!(codes(&pack, &page).is_empty());
        let long = "słowo ".repeat(700);
        let full =
            json!({ "title": "N", "sections": [{ "title": "T", "text": long, "points": [] }] });
        assert!(codes(&[("note".into(), full)], &Styles::new()).is_empty());
    }
}

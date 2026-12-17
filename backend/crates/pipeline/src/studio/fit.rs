//! A material repaired before the check: the animation's timing (Phase 20, moved here from
//! `material.rs`), and (Phase 22 E3, the real-model check of 2026-12-10) what Bielik leaves when
//! its grammar holds it to the pack's counts - the study note says closing sentences again word
//! for word (11 of 67), and the worksheet's parts come back as A, A, B, C, C, A, A, B, C, C.
//! The exit ticket's check question comes as one correct and some wrong answers and leaves as the
//! stored options and answer. Any provider's answer and a pasted chat answer go through it; where
//! nothing repeats and the parts are in order, the material comes out unchanged.

use serde_json::Value;
use std::collections::HashSet;

/// Shortest sentence dropped when it is said again - shorter pieces may be a list's numbers
/// ("1.") or an abbreviation's end ("np.").
const REPEAT_MIN_WORDS: usize = 6;
/// A section's text shorter than this after its repeats went is a scrap, not a section.
const SCRAP_CHARS: usize = 80;

pub(super) fn fitted(kind: &str, v: Value) -> Value {
    let mut v = super::codes::cleaned(v);
    super::leaked::names(&mut v);
    // A spreadsheet's rows hold formulas, which have quotes and commas of their own.
    if kind != "spreadsheet" {
        super::leaked::apart(&mut v);
        if kind != "note" {
            super::leaked::cut(&mut v); // the note's after its parts are joined
        }
    }
    if kind == "worksheet" {
        super::worksheet::joined(&mut v);
    }
    match kind {
        "animation" => animation(v),
        "note" => note(v),
        "worksheet" | "adapted" => parts_in_order(v),
        "exit_ticket" => check_options(v),
        "quiz" | "test" => keys(v),
        _ => v,
    }
}

/// Phase 20: an animation's timing repaired (`domain::studio::animation::fit`).
fn animation(v: Value) -> Value {
    match serde_json::from_value::<domain::studio::animation::Animation>(v.clone()) {
        Ok(mut a) => {
            domain::studio::animation::fit(&mut a);
            serde_json::to_value(a).unwrap_or(v)
        }
        Err(_) => v,
    }
}

/// The note's sections without a sentence said earlier in the note.
fn note(mut v: Value) -> Value {
    super::note::joined(&mut v);
    super::leaked::cut(&mut v);
    let mut seen = HashSet::new();
    if let Some(sections) = v.get_mut("sections").and_then(Value::as_array_mut) {
        let mut scraps = Vec::new();
        for section in sections.iter_mut() {
            let no_points = section["points"].as_array().is_none_or(Vec::is_empty);
            let mut scrap = false;
            if let Some(Value::String(text)) = section.get_mut("text") {
                let kept = without_repeats(text, &mut seen);
                let left = kept.trim().chars().count();
                scrap = no_points && kept != *text && (1..SCRAP_CHARS).contains(&left);
                // A section made only of repeats keeps its text rather than none.
                if !kept.trim().is_empty() {
                    *text = kept;
                }
            }
            scraps.push(scrap);
        }
        // 2026-12-14: a section that only repeated the others and is left with a piece of a
        // sentence ("z pliku CSV do Excela.") goes; a note never loses all its sections.
        if scraps.contains(&false) {
            let mut scraps = scraps.into_iter();
            sections.retain(|_| !scraps.next().unwrap_or(false));
        }
    }
    v
}

/// `text` without the sentences already in `seen`; paragraphs (blank-line separated) with no
/// repeat stay exactly as they were, a paragraph left empty goes.
fn without_repeats(text: &str, seen: &mut HashSet<String>) -> String {
    let mut out = Vec::new();
    for para in text.split("\n\n") {
        let mut kept = String::new();
        let mut dropped = false;
        for (sep, sentence) in sentences(para) {
            let key = sentence.split_whitespace().collect::<Vec<_>>().join(" ");
            let long = key.split(' ').count() >= REPEAT_MIN_WORDS;
            if long && !seen.insert(key) {
                dropped = true;
                continue;
            }
            if !kept.is_empty() {
                kept.push_str(sep);
            }
            kept.push_str(sentence);
        }
        if !dropped {
            out.push(para.to_string());
        } else if !kept.trim().is_empty() {
            out.push(kept);
        }
    }
    out.join("\n\n")
}

/// The sentences of a paragraph, each with the whitespace before it.
fn sentences(p: &str) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    let mut rest = p;
    loop {
        let body = rest.trim_start();
        if body.is_empty() {
            break;
        }
        let sep = &rest[..rest.len() - body.len()];
        let end = sentence_end(body);
        out.push((sep, &body[..end]));
        rest = &body[end..];
    }
    out
}

/// Byte length of the first sentence of `s`: through ".", "!" or "?" before whitespace, or all.
fn sentence_end(s: &str) -> usize {
    let mut after_stop = false;
    for (i, c) in s.char_indices() {
        if after_stop && c.is_whitespace() {
            return i;
        }
        after_stop = matches!(c, '.' | '!' | '?');
    }
    s.len()
}

/// Phase 27: a key that only names the option's letter becomes the option's text.
fn keys(mut v: Value) -> Value {
    for group in v
        .get_mut("variants")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
    {
        for q in group
            .get_mut("questions")
            .and_then(Value::as_array_mut)
            .into_iter()
            .flatten()
        {
            domain::studio::choice::settle(q);
        }
    }
    v
}

/// Phase 27 (the real-model run, 2026-12-14): held to 10-12 tasks, Bielik 3.2 wrote the first three
/// of a worksheet again word for word. Only for a new material: a version for a pupil must keep
/// every task of the lesson it is made from.
pub(super) fn drop_repeated_tasks(kind: &str, v: &mut Value) {
    if !matches!(kind, "worksheet" | "adapted") {
        return;
    }
    if let Some(tasks) = v.get_mut("tasks").and_then(Value::as_array_mut) {
        let mut seen = HashSet::new();
        tasks.retain(|t| {
            seen.insert(format!(
                "{}|{}|{}",
                t["instruction"], t["steps"], t["answer"]
            ))
        });
    }
}

/// Tasks in the order of their parts, A, B, C (a stable sort: the order within a part stays).
fn parts_in_order(mut v: Value) -> Value {
    if let Some(tasks) = v.get_mut("tasks").and_then(Value::as_array_mut) {
        tasks.sort_by_key(|t| match t.get("part").and_then(Value::as_str) {
            Some("A") => 0,
            Some("B") => 1,
            Some("C") => 2,
            _ => 3,
        });
    }
    v
}

/// The check question's `correct` and `wrong` answers as `options` with the `answer`; the correct
/// one's place depends on the question, so it is not always first. A check question already in
/// options (a teacher's edit, an older paste) stays as it is.
fn check_options(mut v: Value) -> Value {
    let Some(check) = v.get_mut("check").and_then(Value::as_object_mut) else {
        return v;
    };
    let (Some(Value::String(correct)), Some(Value::Array(wrong))) =
        (check.remove("correct"), check.remove("wrong"))
    else {
        return v;
    };
    let mut options: Vec<Value> = wrong
        .into_iter()
        .filter(|w| w.as_str().is_some_and(|w| w.trim() != correct.trim()))
        .collect();
    let text = check.get("text").and_then(Value::as_str).unwrap_or("");
    let at = text.chars().count() % (options.len() + 1);
    options.insert(at, Value::String(correct.clone()));
    check.insert("options".into(), Value::Array(options));
    check.insert("answer".into(), Value::String(correct));
    v
}

#[cfg(test)]
mod tests {
    use super::fitted;
    use serde_json::json;

    #[test]
    fn test_a_sentence_said_again_in_the_note_is_dropped_once() {
        let s1 = "Segmentacja rynku pozwala lepiej poznać potrzeby klientów firmy.";
        let note = json!({ "sections": [
            { "title": "1", "text": format!("Pierwsze zdanie sekcji jest tutaj całkiem długie. {s1}") },
            { "title": "2", "text": format!("Kroki: 1. Badanie. 2. Analiza.\n\n{s1}  Nowe zdanie, które zostaje na swoim miejscu.\n\nOstatni akapit bez powtórzeń zostaje.") },
            { "title": "3", "text": s1 } ] });
        let out = fitted("note", note);
        let t = |i: usize| out["sections"][i]["text"].as_str().unwrap().to_string();
        assert!(t(0).ends_with(s1), "the first time stays: {}", t(0));
        assert_eq!(
            t(1),
            "Kroki: 1. Badanie. 2. Analiza.\n\nNowe zdanie, które zostaje na swoim miejscu.\n\nOstatni akapit bez powtórzeń zostaje."
        );
        // A section made only of a repeat keeps it rather than an empty text.
        assert_eq!(t(2), s1);
    }

    #[test]
    fn test_a_scrap_left_after_the_repeats_is_no_section() {
        // 2026-12-14, Bielik 3.0: "Słowniczek" left with "z pliku CSV do Excela."
        let s1 = "Import danych to przenoszenie danych z jednego systemu do drugiego.";
        let section = |text: &str, points: serde_json::Value| json!({ "title": "T", "text": text, "points": points });
        let out = fitted(
            "note",
            json!({ "sections": [
                section(s1, json!([])),
                section(&format!("{s1} z pliku CSV do Excela."), json!([])),
                section(&format!("{s1} Krótko, ale z punktami."), json!(["Punkt."])) ] }),
        );
        let left = out["sections"].as_array().unwrap();
        assert_eq!(left.len(), 2);
        assert_eq!(left[1]["points"], json!(["Punkt."]));
    }

    #[test]
    fn test_short_pieces_and_untouched_notes_stay_as_they_are() {
        let note = json!({ "sections": [
            { "title": "1", "text": "Zobacz np. tabelę.\nKroki: 1. Badanie. 2. Analiza." },
            { "title": "2", "text": "Zobacz np. tabelę. Kroki: 1. Badanie. 2. Analiza." } ] });
        assert_eq!(fitted("note", note.clone()), note);
    }

    #[test]
    fn test_the_worksheet_parts_come_in_order() {
        let ws = json!({ "title": "Karta", "tasks": [
            { "part": "A", "n": 1 }, { "part": "C", "n": 2 }, { "part": "B", "n": 3 },
            { "part": "A", "n": 4 }, { "part": "C", "n": 5 } ] });
        let out = fitted("worksheet", ws);
        let order: Vec<i64> = out["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["n"].as_i64().unwrap())
            .collect();
        assert_eq!(order, [1, 4, 3, 2, 5]);
        let other = json!({ "tasks": [{ "part": "B" }, { "part": "A" }] });
        assert_eq!(fitted("quiz", other.clone()), other);
    }

    #[test]
    fn test_the_check_question_gets_its_options_with_one_answer() {
        let ticket =
            |check| json!({ "title": "Bilet", "prompts": [], "checklist": [], "check": check });
        let out = fitted(
            "exit_ticket",
            ticket(
                json!({ "text": "Pytanie?", "correct": "Tak", "wrong": ["Nie", "Tak ", "Może"], "hint": "h", "feedback": "f" }),
            ),
        );
        let c = &out["check"];
        // The repeat of the correct answer goes; "Pytanie?" (8 characters) puts it third of three.
        assert_eq!(c["options"], json!(["Nie", "Może", "Tak"]));
        assert_eq!(c["answer"], json!("Tak"));
        assert!(c.get("correct").is_none() && c.get("wrong").is_none());
        let check: domain::studio::materials_pack::CheckQuestion =
            serde_json::from_value(c.clone()).unwrap();
        assert_eq!(check.correct(), Some(2));
        // Already in options: unchanged.
        let stored = ticket(
            json!({ "text": "P?", "options": ["a", "b"], "answer": "a", "hint": "", "feedback": "" }),
        );
        assert_eq!(fitted("exit_ticket", stored.clone()), stored);
    }
}

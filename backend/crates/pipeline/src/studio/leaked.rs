//! 2026-12-14 (final check before the pilot teacher's test): the answer's own JSON inside a text of the note.
//! Held to a minimum length of 1,100 characters, Bielik could not close a section's text where it
//! ended, so it wrote the closing brackets and the next fields into the text: "...dane są
//! aktualne.}, {title: Podsumowanie, points: [...". That minimum is gone
//! (`note.rs`); whatever still comes is cut here, at the sentence's end.

use serde_json::Value;

/// Field names of the note, as they stand in what leaks.
const FIELDS: [&str; 15] = [
    "title",
    "text",
    "points",
    "sections",
    "terms",
    "term",
    "explanation",
    "example",
    "remember",
    "tytul",
    "wyjasnienie",
    "rozwiniecie",
    "przyklad",
    "wskazowka",
    "punkty",
];

/// Cut the leaked JSON from every text of `v`.
pub(super) fn cut(v: &mut Value) {
    match v {
        Value::String(s) => {
            if let Some(end) = leak(s) {
                s.truncate(end);
            }
        }
        Value::Array(a) => a.iter_mut().for_each(cut),
        Value::Object(o) => o.values_mut().for_each(cut),
        _ => {}
    }
}

/// A list without the entries that are only the name of the next field: closing a slide's points,
/// Bielik wrote "refs" or "refs':[" as one more point (2026-12-14, two splits of three).
pub(super) fn names(v: &mut Value) {
    match v {
        Value::Array(a) => {
            a.retain(|x| !x.as_str().is_some_and(is_name));
            a.iter_mut().for_each(names);
        }
        Value::Object(o) => o.values_mut().for_each(names),
        _ => {}
    }
}

/// "refs", "refs':[", "bullets: [" - but a word of the lesson ("notes", "example") stays unless
/// JSON signs follow it.
fn is_name(s: &str) -> bool {
    let word = s.trim_matches(|c: char| !c.is_alphanumeric());
    match word {
        "refs" | "bullets" => true,
        "notes" | "example" | "points" | "hints" => s.contains(':') || s.contains('['),
        _ => false,
    }
}

/// Where the text ends and the answer's JSON starts: after a sentence's end come closing
/// brackets and then a field's name or nothing more. Brackets inside a sentence (a set, a piece
/// of code, a footnote) do not follow a sentence's end and stay.
fn leak(s: &str) -> Option<usize> {
    s.char_indices()
        .filter(|(_, c)| matches!(c, '.' | '!' | '?'))
        .map(|(i, c)| i + c.len_utf8())
        .find(|&end| {
            let after = &s[end..];
            let rest =
                after.trim_start_matches(|c: char| c.is_whitespace() || "'`\"[]{},".contains(c));
            let run = &after[..after.len() - rest.len()];
            run.contains([']', '}']) && (rest.is_empty() || starts_with_field(rest))
        })
}

fn starts_with_field(s: &str) -> bool {
    let word = s.len()
        - s.trim_start_matches(|c: char| c.is_ascii_alphabetic())
            .len();
    FIELDS.contains(&&s[..word])
        && s[word..]
            .trim_start_matches(['"', '\'', '`', ' '])
            .starts_with(':')
}

#[cfg(test)]
mod tests {
    use super::{cut, names};
    use serde_json::json;

    #[test]
    fn test_the_answers_json_leaves_the_text() {
        // Each from a real answer of Bielik 3.0 or 3.2, 2026-12-14.
        for (from, to) in [
            (
                "Dane muszą być aktualne.}, {title: Podsumowanie, points: [\"Baza",
                "Dane muszą być aktualne.",
            ),
            (
                "Osiągać lepsze wyniki.}, points: []}, ], [{\"title\": \"Jak",
                "Osiągać lepsze wyniki.",
            ),
            (
                "Przed utratą.}, points: []}, [{\"term\": \"Baza danych\"",
                "Przed utratą.",
            ),
            ("Aby wizualizować dane.}, {", "Aby wizualizować dane."),
            ("Aktualizuj bazę danych.'],", "Aktualizuj bazę danych."),
            (
                "Dbaj o efektywność.```], `points`:[`Typowe",
                "Dbaj o efektywność.",
            ),
        ] {
            let mut v = json!({ "sections": [{ "text": from, "points": [from] }] });
            cut(&mut v);
            assert_eq!(v, json!({ "sections": [{ "text": to, "points": [to] }] }));
        }
    }

    #[test]
    fn test_brackets_of_the_lesson_stay() {
        for s in [
            "Zbiór A = {1, 2}, {3} to jego podzbiór.",
            "Zapis obiektu: {\"title\": \"Lalka\"}, {\"title\": \"Potop\"}.",
            "Tak pisze autor [...]. Dalej: \"Litwo!\" {apostrofa}.",
            "Wpisz nagłówki (np. Imię, E-mail). Potem dane.",
        ] {
            let mut v = json!(s);
            cut(&mut v);
            assert_eq!(v, json!(s));
        }
    }

    #[test]
    fn test_a_fields_name_is_not_a_point() {
        let mut v = json!({ "slides": [{ "bullets": ["Cel lekcji", "refs':[", "refs", "notes", "Notes: [", "notes: ["],
            "refs": ["worksheet/tasks/0"] }] });
        names(&mut v);
        assert_eq!(
            v,
            json!({ "slides": [{ "bullets": ["Cel lekcji", "notes", "Notes: ["], "refs": ["worksheet/tasks/0"] }] })
        );
    }
}

//! 2026-12-14 (final check before the pilot teacher's test): the answer's own JSON inside a text of the note.
//! Held to a minimum length of 1,100 characters, Bielik could not close a section's text where it
//! ended, so it wrote the closing brackets and the next fields into the text: "...dane są
//! aktualne.}, {title: Podsumowanie, points: [...". That minimum is gone
//! (`note.rs`); whatever still comes is cut here, at the sentence's end.

use serde_json::Value;

/// Field names of the materials, as they stand in what leaks.
const FIELDS: [&str; 24] = [
    "answer",
    "bullets",
    "hints",
    "instruction",
    "kind",
    "minutes",
    "notes",
    "options",
    "steps",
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

/// Two entries of a list written as one: closing a slide's point, Bielik wrote the next one into it
/// (2026-12-15, the sample lesson of build 060: "... i wybierz 'Wykres','Wybierz typ wykresu").
pub(super) fn apart(v: &mut Value) {
    match v {
        Value::Array(a) => {
            *a = std::mem::take(a)
                .into_iter()
                .flat_map(|x| match x {
                    Value::String(s) => parts(s).into_iter().map(Value::String).collect(),
                    other => vec![other],
                })
                .collect();
            a.iter_mut().for_each(apart);
        }
        Value::Object(o) => o.values_mut().for_each(apart),
        _ => {}
    }
}

/// The sides of the first `','` (or `","`) in `s` from `from` on: where it is, its sign, the text
/// after it.
fn joint(s: &str, from: usize) -> Option<(usize, char, &str)> {
    s[from..]
        .char_indices()
        .filter(|(_, c)| matches!(c, '\'' | '"' | '`'))
        .find_map(|(i, quote)| {
            let i = from + i;
            let right = s[i + 1..].strip_prefix(',')?.trim_start();
            Some((i, quote, right.strip_prefix(quote)?))
        })
}

/// Whether a word quoted with `quote` is still open at the end of `s`. A Polish pair „..." opens
/// with its own sign and may close with a plain one.
fn opened(s: &str, quote: char) -> bool {
    s.chars()
        .filter(|c| *c == quote || (quote == '"' && matches!(c, '„' | '”')))
        .count()
        % 2
        == 1
}

/// The entries in `s`: cut at `','` (or `","`) between a word's or a sentence's end and a capital
/// letter. In a list of quoted words ("'Imię','Nazwisko'") the sign before the comma closes a word
/// opened on the left, and the one after it opens a word that the next sign closes; where one of
/// these is missing, the signs are the answer's JSON.
fn parts(s: String) -> Vec<String> {
    let mut from = 0;
    while let Some((i, quote, right)) = joint(&s, from) {
        from = i + 1;
        let left = &s[..i];
        let ends = |c: char| c.is_alphanumeric() || ".!?)".contains(c);
        if !left.ends_with(ends) || !right.starts_with(|c: char| c.is_uppercase()) {
            continue;
        }
        let opened_left = opened(left, quote);
        // A sign after a space or a bracket opens another word instead of closing this one.
        let closed = right
            .find(quote)
            .is_some_and(|q| right[..q].ends_with(|c: char| !c.is_whitespace() && c != '('));
        if opened_left && closed {
            continue;
        }
        let first = if opened_left { &s[..=i] } else { left };
        let mut second = right.to_string();
        if closed && second.ends_with(quote) && opened(&second, quote) {
            second.pop();
        } else if !closed && joint(&second, 0).is_none() && opened(&second, quote) {
            second.push(quote); // the word's own closing sign ended the text
        }
        let mut out = vec![first.to_string()];
        out.extend(parts(second));
        return out;
    }
    vec![s]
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

/// Where the text ends and the answer's JSON starts.
fn leak(s: &str) -> Option<usize> {
    match (after_sentence(s), next_field(s)) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// After a sentence's end come closing brackets and then a field's name or nothing more. Brackets
/// inside a sentence (a set, a piece of code, a footnote) do not follow a sentence's end and stay;
/// so do those opened in the text itself (an example of JSON).
fn after_sentence(s: &str) -> Option<usize> {
    s.char_indices()
        .filter(|(_, c)| matches!(c, '.' | '!' | '?'))
        .map(|(i, c)| i + c.len_utf8())
        .find(|&end| {
            let (text, after) = s.split_at(end);
            let rest =
                after.trim_start_matches(|c: char| c.is_whitespace() || "'`\"[]{},".contains(c));
            let run = &after[..after.len() - rest.len()];
            run.contains([']', '}'])
                && !in_brackets(text)
                && (rest.is_empty() || starts_with_field(rest))
        })
}

/// 2026-12-15: the next field without any bracket - "... danych.','points':5," in a quiz's key,
/// "... 'Schudnij 10 kg w miesiąc!','notes" in a slide's example. The sign before the comma stays
/// where it closes a word of the text.
fn next_field(s: &str) -> Option<usize> {
    let mut from = 0;
    while let Some((i, quote, right)) = joint(s, from) {
        from = i + 1;
        if !in_brackets(&s[..i]) && (FIELDS.contains(&right) || starts_with_field(right)) {
            return Some(if opened(&s[..i], quote) { i + 1 } else { i });
        }
    }
    None
}

fn in_brackets(s: &str) -> bool {
    s.matches(['[', '{']).count() > s.matches([']', '}']).count()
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
    use super::{apart, cut, names};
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
                "Dodanie wykresów dla lepszej prezentacji danych.','points':5,",
                "Dodanie wykresów dla lepszej prezentacji danych.",
            ),
            (
                "Nagłówek: 'Schudnij 10 kg w miesiąc!','notes",
                "Nagłówek: 'Schudnij 10 kg w miesiąc!'",
            ),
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
            "Pola rekordu: 'title','notes' i 'text'.",
            "Wynik: {\"text\": \"Koniec.\"}",
            "Plik ma dwa pola: {\"text\": \"Koniec.\", \"title\": \"Potop\"}",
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

    #[test]
    fn test_two_points_written_as_one_come_apart() {
        for (from, to) in [
            (
                "Kliknij na 'Wstaw' i wybierz 'Wykres','Wybierz typ wykresu, np. kolumnowy",
                json!([
                    "Kliknij na 'Wstaw' i wybierz 'Wykres'",
                    "Wybierz typ wykresu, np. kolumnowy"
                ]),
            ),
            (
                "Obietnica: 'Schudnij 10 kg!','Dowód: '1000 klientów!",
                json!(["Obietnica: 'Schudnij 10 kg!'", "Dowód: '1000 klientów!'"]),
            ),
            (
                "Otwórz plik.\", \"Wpisz dane\",\"Zapisz\"",
                json!(["Otwórz plik.", "Wpisz dane", "Zapisz"]),
            ),
        ] {
            let mut v = json!({ "bullets": [from, "Dalej"] });
            apart(&mut v);
            let mut want = to.as_array().unwrap().clone();
            want.push(json!("Dalej"));
            assert_eq!(v, json!({ "bullets": want }));
        }
        // Quoted words, code, signs and formulas of the lesson stay as they are.
        for s in [
            "Wpisz nagłówki: 'Imię','Nazwisko','Adres'",
            "Wpisz 'Jan Kowalski', 'Warszawa' w kolumny.",
            "print(\"Ala\",\"Kot\")",
            "Rozdziel dane znakiem ','Excel zrobi resztę",
            "Wybierz „Wstaw\", \"Wykres\" i typ",
        ] {
            let mut v = json!([s]);
            apart(&mut v);
            assert_eq!(v, json!([s]));
        }
    }
}

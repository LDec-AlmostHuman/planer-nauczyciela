//! Phase 27 (the pilot teacher's test 4: "odpowiedź w kluczu nie pasuje do żadnej odpowiedzi z wyboru … Jak
//! mogło dojść do takiego błędu?"): the model writes the options and the key apart, so the key may
//! say "B", "b) …" or repeat an option in other words. One rule finds the option a key means -
//! used to write the key as the option's own text, and by the check that warns when none fits.

use serde_json::Value;

/// An option or a key to compare: lower case, without the label ("a)", "B.") and end marks.
fn bare(s: &str) -> String {
    let s = s.trim().to_lowercase();
    let s = label(&s).map_or(s.as_str(), |(_, rest)| rest);
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(|c: char| matches!(c, '.' | ',' | ';' | ':' | '"' | '„' | '”' | '“' | ' '))
        .to_string()
}

/// The label of "b) tekst", "b. tekst", "b: tekst": its place (0 for "a") and the text after it.
fn label(s: &str) -> Option<(usize, &str)> {
    let mut chars = s.chars();
    let c = chars.next().filter(char::is_ascii_alphabetic)?;
    chars.next().filter(|m| matches!(m, ')' | '.' | ':'))?;
    let place = usize::from(c.to_ascii_lowercase() as u8 - b'a');
    Some((place, s[2..].trim()))
}

/// `part` in `text` as whole words ("10" is not in "100").
fn has_words(text: &str, part: &str) -> bool {
    !part.is_empty()
        && text.match_indices(part).any(|(i, _)| {
            let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
            edge(text[..i].chars().next_back()) && edge(text[i + part.len()..].chars().next())
        })
}

/// The option the key means: its text, its letter, or the option inside the key's sentence.
pub fn meant(options: &[String], answer: &str) -> Option<usize> {
    let key = bare(answer);
    if answer.trim().is_empty() {
        return None;
    }
    let bares: Vec<String> = options.iter().map(|o| bare(o)).collect();
    // A key that is only a letter ("b)") has no text of its own.
    if !key.is_empty()
        && let Some(i) = bares.iter().position(|o| *o == key)
    {
        return Some(i);
    }
    // "B", "b)", "Odpowiedź: b", "Poprawna odpowiedź B) …".
    let lower = answer.trim().to_lowercase();
    let mut rest = lower.as_str();
    for word in [
        "poprawna",
        "prawidłowa",
        "odpowiedź",
        "odpowiedz",
        "odp.",
        "to",
        ":",
    ] {
        rest = rest.strip_prefix(word).unwrap_or(rest).trim_start();
    }
    let alone = rest.trim_end_matches(['.', ')']);
    let place = match alone.as_bytes() {
        [c] if c.is_ascii_alphabetic() => Some(usize::from(c - b'a')),
        _ => label(rest).map(|(i, _)| i),
    };
    if let Some(i) = place.filter(|i| *i < options.len()) {
        return Some(i);
    }
    // The longest option said in the key ("Baza relacyjna, bo …"), or the key as a part of
    // exactly one option.
    let said = bares
        .iter()
        .enumerate()
        .filter(|(_, o)| has_words(&key, o))
        .max_by_key(|(_, o)| o.len());
    if let Some((i, _)) = said {
        return Some(i);
    }
    let mut inside = bares
        .iter()
        .enumerate()
        .filter(|(_, o)| key.chars().count() >= 3 && has_words(o, &key));
    match (inside.next(), inside.next()) {
        (Some((i, _)), None) => Some(i),
        _ => None,
    }
}

/// The question's options as texts.
pub fn options(q: &Value) -> Vec<String> {
    q.get("options")
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |a| {
            a.iter()
                .filter_map(|o| o.as_str().map(str::to_string))
                .collect()
        })
}

/// A choice question nobody can mark: fewer than two options, or a key that means none of them.
pub fn broken(q: &Value) -> bool {
    if q.get("kind").and_then(Value::as_str) != Some("choice") {
        return false;
    }
    let o = options(q);
    let key = q.get("answer").and_then(Value::as_str).unwrap_or_default();
    o.len() < 2 || meant(&o, key).is_none()
}

/// Whether a choice question gives the same answer to choose twice (the real-model run of
/// 2026-12-14: three of four options were the same text, so "the right one" was three letters).
pub fn repeats(q: &Value) -> bool {
    let o = options(q);
    q.get("kind").and_then(Value::as_str) == Some("choice") && distinct(&o).len() < o.len()
}

/// The question without the options said again, its key written as an option's text: a letter in
/// the key would count the dropped ones.
pub fn drop_repeats(q: &mut Value) {
    if !repeats(q) {
        return;
    }
    let o = options(q);
    let key = q.get("answer").and_then(Value::as_str).unwrap_or_default();
    if let Some(i) = meant(&o, key) {
        q["answer"] = Value::String(o[i].clone());
    }
    q["options"] = distinct(&o).into_iter().cloned().collect();
}

fn distinct(options: &[String]) -> Vec<&String> {
    let mut seen = std::collections::HashSet::new();
    options.iter().filter(|o| seen.insert(bare(o))).collect()
}

/// The key written as the option it means, when it only names the letter - the pupils' options
/// have their own letters in the document.
pub fn settle(q: &mut Value) {
    if q.get("kind").and_then(Value::as_str) != Some("choice") {
        return;
    }
    let o = options(q);
    let key = q
        .get("answer")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    if let Some(i) = meant(&o, &key)
        && !has_words(&bare(&key), &bare(&o[i]))
    {
        q["answer"] = Value::String(o[i].clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn opts() -> Vec<String> {
        ["Nazwa klienta", "Adres e-mail", "100", "10"]
            .map(String::from)
            .to_vec()
    }

    #[test]
    fn test_the_key_by_text_letter_or_sentence() {
        assert_eq!(meant(&opts(), "adres e-mail."), Some(1));
        assert_eq!(meant(&opts(), "B"), Some(1));
        assert_eq!(meant(&opts(), "b) adres e-mail"), Some(1));
        assert_eq!(meant(&opts(), "Poprawna odpowiedź: c"), Some(2));
        assert_eq!(
            meant(&opts(), "Adres e-mail, bo pozwala wysłać ofertę"),
            Some(1)
        );
        assert_eq!(meant(&opts(), "10"), Some(3));
        assert_eq!(meant(&opts(), "klienta"), Some(0));
    }

    #[test]
    fn test_the_same_option_twice() {
        let mut q = json!({ "kind": "choice", "answer": "c",
            "options": ["a) Pole", "b) pole.", "c) Rekord", "d) Arkusz"] });
        assert!(repeats(&q));
        drop_repeats(&mut q);
        assert_eq!(q["options"], json!(["a) Pole", "c) Rekord", "d) Arkusz"]));
        assert_eq!(q["answer"], "c) Rekord");
        assert!(!repeats(&q) && !broken(&q));
        assert!(!repeats(
            &json!({ "kind": "open", "options": ["x", "x"], "answer": "" })
        ));
    }

    #[test]
    fn test_labelled_options_and_a_key_that_fits_none() {
        let o = ["A) Rekord", "B) Pole"].map(String::from).to_vec();
        assert_eq!(meant(&o, "Pole"), Some(1));
        assert_eq!(meant(&o, "Tabela"), None);
        assert_eq!(meant(&o, "e"), None);
        assert_eq!(meant(&o, ""), None);
        // A Polish sentence starting with the word "a" is not the letter A.
        assert_eq!(meant(&o, "a więc tabela"), None);
    }

    #[test]
    fn test_settle_writes_the_option_for_a_bare_letter() {
        let mut q = json!({ "kind": "choice", "options": ["Rekord", "Pole"], "answer": "b)" });
        settle(&mut q);
        assert_eq!(q["answer"], "Pole");
        let mut why =
            json!({ "kind": "choice", "options": ["Rekord", "Pole"], "answer": "Pole, bo tak" });
        settle(&mut why);
        assert_eq!(why["answer"], "Pole, bo tak");
        assert!(!broken(&why));
        assert!(broken(
            &json!({ "kind": "choice", "options": ["Rekord", "Pole"], "answer": "Tabela" })
        ));
        assert!(!broken(
            &json!({ "kind": "open", "options": [], "answer": "Tabela" })
        ));
    }
}

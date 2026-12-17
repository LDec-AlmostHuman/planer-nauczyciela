//! Phase 27 (the real-model run of the pilot teacher's test 3, 2026-12-14): codes of items left in the texts.
//! A slide and a scenario step say in `refs` which task they use (`worksheet/tasks/1`). Bielik
//! wrote the code in the visible text too: "Wprowadź dane zgodnie z kartą pracy
//! (worksheet/tasks/1)." - on a slide the pupils see. A code in brackets goes, one inside a
//! sentence becomes the material's name and the number as the pupils see it.

use serde_json::Value;

/// `v` with the codes taken out of every text; `refs` stay as they are.
pub(super) fn cleaned(mut v: Value) -> Value {
    clean(&mut v);
    v
}

fn clean(v: &mut Value) {
    match v {
        Value::String(s) if s.contains('/') => *s = text(s),
        Value::Array(a) => a.iter_mut().for_each(clean),
        Value::Object(o) => o
            .iter_mut()
            .filter(|(k, _)| k.as_str() != "refs")
            .for_each(|(_, x)| clean(x)),
        _ => {}
    }
}

fn text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(open) = rest.find('(') {
        let (before, from) = rest.split_at(open);
        let Some(close) = from.find(')') else { break };
        named(before, &mut out);
        let inside = &from[1..close];
        if only_codes(inside) {
            out.truncate(out.trim_end().len());
        } else {
            out.push('(');
            named(inside, &mut out);
            out.push(')');
        }
        rest = &from[close + 1..];
    }
    named(rest, &mut out);
    out
}

/// Whether the text in brackets is codes and nothing else.
fn only_codes(s: &str) -> bool {
    let mut words = s
        .split([',', ';', ' '])
        .filter(|w| !w.is_empty())
        .peekable();
    words.peek().is_some() && words.all(|w| name(w).is_some())
}

/// Append `s` to `out` with every code written as a name.
fn named(s: &str, out: &mut String) {
    let code = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '/';
    let mut rest = s;
    while !rest.is_empty() {
        let word = rest.find(|c| !code(c)).unwrap_or(rest.len());
        if word == 0 {
            let gap = rest.find(code).unwrap_or(rest.len());
            out.push_str(&rest[..gap]);
            rest = &rest[gap..];
            continue;
        }
        match name(&rest[..word]) {
            Some(n) => out.push_str(&n),
            None => out.push_str(&rest[..word]),
        }
        rest = &rest[word..];
    }
}

/// `worksheet/tasks/1` as "karta pracy, nr 2"; `None` for anything that is not an item's code.
fn name(word: &str) -> Option<String> {
    let mut parts = word.split('/');
    let kind = domain::studio::kind_of(parts.next()?)?;
    let list = parts.next()?;
    if list.is_empty() || !list.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
        return None;
    }
    // A quiz's code goes on (`quiz/variants/0/questions/2`): the last number is the item's.
    let n: usize = parts.next_back()?.parse().ok()?;
    Some(format!("{}, nr {}", kind.name, n + 1))
}

#[cfg(test)]
mod tests {
    use super::cleaned;
    use serde_json::json;

    #[test]
    fn test_codes_leave_the_visible_text_and_stay_in_refs() {
        let v = cleaned(
            json!({ "slides": [{ "refs": ["worksheet/tasks/1"], "bullets": [
            "Krok 1: Wprowadź dane zgodnie z kartą pracy (worksheet/tasks/1).",
            "Rozwiąż worksheet/tasks/0 w parach",
            "Sprawdź (worksheet/tasks/0, quiz/variants/0/questions/2)",
            "Zadanie (patrz worksheet/tasks/2) na koniec"
        ] }] }),
        );
        assert_eq!(v["slides"][0]["refs"][0], "worksheet/tasks/1");
        assert_eq!(
            v["slides"][0]["bullets"],
            json!([
                "Krok 1: Wprowadź dane zgodnie z kartą pracy.",
                "Rozwiąż karta pracy ucznia, nr 1 w parach",
                "Sprawdź",
                "Zadanie (patrz karta pracy ucznia, nr 3) na koniec"
            ])
        );
    }

    #[test]
    fn test_other_texts_stay_exactly_as_they_were() {
        for t in [
            "Prędkość 90 km/h (patrz tabela 1/2)",
            "https://pl.wikipedia.org/wiki/Baza_danych/1",
            "=SUMA(B2:B10)/COUNT(B2:B10)",
            "nawias (bez końca i/lub więcej",
            "note/taking i quiz/",
            "",
        ] {
            assert_eq!(cleaned(json!(t)), json!(t));
        }
    }
}

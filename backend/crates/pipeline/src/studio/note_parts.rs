//! 2026-12-14: the full study note written by a local model one section at a time. The user's rule
//! of that day: "That Bielik is slower is ok, quality of the output is more important".
//!
//! In one answer Bielik 11B gives every section two or three general sentences (440-750 words in
//! all) and, when made to write more, the JSON of the answer (`note.rs`). Asked for one section,
//! with those before it to read, it gives worked steps, a real example and the mistakes with their
//! causes, and nothing has to be forced.
//!
//! Only for a model on the school's own computer. ChatGPT and Claude write a long note in one
//! answer, and there the teacher would pay for seven requests.

use super::{material, prompts, prompts_item};
use crate::{ATTEMPTS, PipelineError};
use domain::generation::Usage;
use domain::studio::MaterialTask;
use llm::{Hint, Provider, Request, Tier};
use serde_json::{Value, json};

/// the pilot teacher's six sections: the name, what belongs in it, and how many words.
const SECTIONS: [(&str, &str, &str); 6] = [
    (
        "Czym to jest",
        "definicja prostymi słowami, najważniejsze pojęcia i jak się ze sobą łączą",
        "200-250",
    ),
    (
        "Dlaczego to ważne",
        "po co się tego uczyć, zastosowanie w życiu, w nauce lub w zawodzie, co się dzieje, gdy się tego nie umie",
        "200-250",
    ),
    (
        "Krok po kroku",
        "jak to działa albo jak to zrobić - kolejne kroki na jednym przykładzie, od początku do końca, każdy krok w osobnym akapicie",
        "200-250",
    ),
    (
        "Czym to nie jest",
        "z czym się to myli, kontrprzykłady i przypadki graniczne, po czym poznać różnicę",
        "200-250",
    ),
    (
        "Typowe błędy i jak ich uniknąć",
        "trzy lub cztery konkretne błędy uczniów, każdy w osobnym akapicie: jak wygląda, skąd się bierze, jak zrobić dobrze",
        "200-250",
    ),
    (
        "Podsumowanie",
        "najważniejsze myśli całej notatki powiązane ze sobą, bez nowych wiadomości i bez powtarzania przykładów",
        "120-160",
    ),
];

/// The whole note, section by section, then its title, glossary and "Zapamiętaj".
pub(super) async fn written(
    p: &Provider,
    task: &MaterialTask,
    usage: &mut Usage,
) -> Result<Value, PipelineError> {
    let mut done = String::new();
    let mut sections = Vec::new();
    for (i, (name, about, words)) in SECTIONS.iter().enumerate() {
        let ask = format!(
            "Teraz napisz TYLKO sekcję {} z 6: \"{name}\" - {about}. Zwróć obiekt z polami: tytul - tytuł sekcji związany \
z tematem; tekst - {words} słów zwykłego tekstu dla ucznia, bez gwiazdek i innych znaków formatowania, w akapitach oddzielonych \
pustym wierszem, z konkretami (dane, cytat, sytuacja); punkty - 2-5 krótkich punktów do zapamiętania. Nie powtarzaj zdań ani \
przykładów z gotowych sekcji. Nie pisz pozostałych sekcji ani słowniczka.",
            i + 1
        );
        let v = asked(p, task, &done, &ask, section_schema(), usage, |v| {
            let text = v["tekst"].as_str().unwrap_or_default().trim();
            if text.is_empty() {
                return Err("pole tekst jest puste".into());
            }
            Ok(())
        })
        .await?;
        let title = plain(v["tytul"].as_str().unwrap_or(name));
        let text = plain(v["tekst"].as_str().unwrap_or_default());
        let points: Vec<String> = v["punkty"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(plain)
            .collect();
        done.push_str(&format!("\n{}. {title}\n{text}\n", i + 1));
        sections.push(json!({ "title": title, "text": text, "points": points }));
    }
    let ask = "Wszystkie sekcje są gotowe. Napisz do nich: title - tytuł całej notatki; terms - słowniczek 5-10 najważniejszych pojęć \
z tych sekcji (pojęcie, wyjaśnienie, przykład); remember - 3-5 zdań \"Zapamiętaj\". Nie pisz sekcji.";
    let mut note = asked(p, task, &done, ask, rest_schema(task), usage, |_| Ok(())).await?;
    note["sections"] = Value::Array(sections);
    Ok(note)
}

/// One request of the note. What is the same in all of them stands first, so a local server reads
/// it once (its prompt cache) and then only the section before.
async fn asked(
    p: &Provider,
    task: &MaterialTask,
    done: &str,
    ask: &str,
    schema: Value,
    usage: &mut Usage,
    check: impl Fn(&Value) -> Result<(), String>,
) -> Result<Value, PipelineError> {
    let ready = if done.is_empty() {
        String::new()
    } else {
        format!("\nGotowe sekcje:\n{done}")
    };
    let request = |related: usize| {
        format!(
            "{}{}\n\nTę notatkę piszesz po jednej sekcji.{ready}\n{ask}",
            material::head_with(task, related),
            material::part(task)
        )
    };
    let mut req = Request {
        tier: Tier::Lessons,
        system: prompts::SYSTEM.into(),
        user: request(prompts_item::RELATED_CHARS),
        schema,
        max_tokens: 4_000,
        hint: Hint::StudioMaterial {
            topic: task.input.topic.clone(),
            kind: task.kind.clone(),
        },
    };
    let mut last = String::new();
    for attempt in 1..=ATTEMPTS {
        let c = p.complete(&req).await?;
        usage.input_tokens += c.input_tokens;
        usage.output_tokens += c.output_tokens;
        match serde_json::from_str::<Value>(&c.text) {
            Ok(v) => match check(&v) {
                Ok(()) => return Ok(v),
                Err(e) => last = e,
            },
            // The context is full: the materials already made are named in fewer words.
            Err(e) if e.is_eof() => last = material::CUT.into(),
            Err(e) => last = e.to_string(),
        }
        tracing::warn!(attempt, error = %last, "note section rejected");
        let related = if last == material::CUT {
            prompts_item::RELATED_SHORT
        } else {
            prompts_item::RELATED_CHARS
        };
        req.user = format!(
            "{}\n\nTwoja poprzednia odpowiedź nie przeszła sprawdzenia ({last}). Napisz ją jeszcze raz.",
            request(related)
        );
    }
    Err(PipelineError::Invalid(last))
}

fn section_schema() -> Value {
    let text = |max: u64| json!({ "type": "string", "maxLength": max });
    json!({ "type": "object", "additionalProperties": false, "required": ["tytul", "tekst", "punkty"], "properties": {
        "tytul": text(150),
        "tekst": text(super::schemas::NOTE_SECTION_MAX_CHARS),
        "punkty": { "type": "array", "minItems": 2, "maxItems": 5, "items": text(200) } } })
}

/// The note's other fields, as its own schema has them.
fn rest_schema(task: &MaterialTask) -> Value {
    let full = material::schema(task);
    let mut props = serde_json::Map::new();
    for name in ["title", "terms", "remember"] {
        props.insert(name.into(), full["properties"][name].clone());
    }
    json!({ "type": "object", "additionalProperties": false, "required": ["title", "terms", "remember"], "properties": props })
}

/// Plain text: Bielik marks words with asterisks here and there, and the note shows them as they
/// are. A sign that stands alone (2 * 3) or inside a word stays.
fn plain(text: &str) -> String {
    let text = text.replace("**", "");
    let c: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let blank = |x: Option<&char>| x.is_none_or(|x| x.is_whitespace());
    let edge = |x: Option<&char>| x.is_none_or(|x| !x.is_alphanumeric());
    let mut open = false;
    for (i, ch) in c.iter().enumerate() {
        let before = i.checked_sub(1).and_then(|j| c.get(j));
        let after = c.get(i + 1);
        if *ch == '*' {
            let closes_later = || {
                c[i + 1..]
                    .iter()
                    .take_while(|x| **x != '\n')
                    .any(|x| *x == '*')
            };
            if !open && edge(before) && !blank(after) && closes_later() {
                open = true;
                continue;
            }
            if open && !blank(before) && edge(after) {
                open = false;
                continue;
            }
        }
        if *ch == '\n' {
            open = false;
        }
        out.push(*ch);
    }
    out.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::plain;

    #[test]
    fn test_the_asterisks_of_bold_and_italics_go() {
        // From a real answer of Bielik 3.0, 2026-12-14.
        assert_eq!(
            plain("1. **Błąd: złe dane**\n   *Przykład:* Uczeń pisze różnie."),
            "1. Błąd: złe dane\n   Przykład: Uczeń pisze różnie."
        );
        for same in ["Pole to 2 * 3 * 4 cm.", "=A1*B1 i =A2*B2", "Cena* bez VAT."] {
            assert_eq!(plain(same), same);
        }
    }
}

//! Phase 27 (the pilot teacher's test 4: "Aplikacja sama sobie wygenerowała babola?"): the quiz came with a
//! key that fits none of the options, and the only way out was to make the whole quiz again - ten
//! minutes on a laptop, with the next mistake as likely as the first. Now such a question alone
//! is written again, with the correct answer and the wrong ones apart (the shape that cured the
//! exit ticket's check question in Phase 22 E3), so its key always is one of its options. The same
//! for a question with one option written twice (Bielik 3.2 gave three equal ones of four).

use super::{prompts, schemas};
use domain::generation::Usage;
use domain::studio::{DesignInput, StudioContext, choice, items};
use llm::{Hint, Provider, Request, Tier};
use serde_json::{Value, json};

/// Most questions written again in one material; more than that is another kind of failure.
const MOST: usize = 6;

/// Write the questions nobody can mark again. Whatever cannot be repaired stays as it was - the
/// teacher then sees the check's warning at the question.
pub(super) async fn questions(
    p: &Provider,
    kind: &str,
    context: &StudioContext,
    input: &DesignInput,
    content: &mut Value,
    usage: &mut Usage,
) {
    if !matches!(kind, "quiz" | "test") {
        return;
    }
    let broken: Vec<(String, Value)> = items::items(kind, content)
        .into_iter()
        .filter(|(_, q)| choice::broken(q) || choice::repeats(q))
        .map(|(path, q)| (path, q.clone()))
        .take(MOST)
        .collect();
    for (path, q) in broken {
        let req = Request {
            tier: Tier::Outline,
            system: prompts::SYSTEM.into(),
            user: user(context, input, &q),
            schema: schemas::choice(),
            max_tokens: 1_200,
            hint: Hint::StudioChoice,
        };
        let Ok(c) = p.complete(&req).await else {
            return;
        };
        usage.input_tokens += c.input_tokens;
        usage.output_tokens += c.output_tokens;
        match repaired(&q, &c.text) {
            Some(new) => {
                if let Some(slot) = content.pointer_mut(&path) {
                    *slot = new;
                }
                tracing::info!(kind, path, "choice question repaired");
            }
            None => {
                if let Some(slot) = content.pointer_mut(&path) {
                    choice::drop_repeats(slot);
                }
                tracing::warn!(kind, path, "choice question could not be repaired");
            }
        }
    }
}

fn user(c: &StudioContext, i: &DesignInput, q: &Value) -> String {
    format!(
        "{}\nTo pytanie wyboru ma {}:\n{}\n\n\
Popraw je: zachowaj treść i trudność pytania, podaj jedną poprawną odpowiedź (correct) i 2-3 wiarygodne, ale błędne \
(wrong). Odpowiedzi krótkie, bez liter przed nimi (bez \"a)\", \"b)\") \
ani \"wszystkie powyższe\".",
        prompts::brief(c, i, &[]),
        if choice::broken(q) {
            "klucz, który nie pasuje do żadnej odpowiedzi do wyboru"
        } else {
            "kilka takich samych odpowiedzi do wyboru"
        },
        q
    )
}

/// The question with its new options and key; the correct one's place depends on the question, so
/// it is not always the first. `None` when the answer cannot be used.
pub(super) fn repaired(q: &Value, text: &str) -> Option<Value> {
    let v: Value = serde_json::from_str(text).ok()?;
    let correct = v.get("correct")?.as_str()?.trim().to_string();
    let ask = v.get("text")?.as_str()?.trim().to_string();
    let mut options: Vec<String> = Vec::new();
    for w in v.get("wrong")?.as_array()?.iter().filter_map(Value::as_str) {
        let w = w.trim().to_string();
        if !w.is_empty() && w != correct && !options.contains(&w) {
            options.push(w);
        }
    }
    if correct.is_empty() || ask.is_empty() || options.is_empty() {
        return None;
    }
    options.insert(ask.chars().count() % (options.len() + 1), correct.clone());
    let mut out = q.clone();
    out["text"] = json!(ask);
    out["options"] = json!(options);
    out["answer"] = json!(correct);
    (!choice::broken(&out) && !choice::repeats(&out)).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_a_repaired_question_keeps_its_points_and_has_its_key_among_the_options() {
        let q = json!({ "text": "Co to rekord?", "kind": "choice", "points": 2,
            "options": ["Kolumna", "Arkusz"], "answer": "Wiersz tabeli" });
        assert!(choice::broken(&q));
        let new = repaired(
            &q,
            r#"{"text":"Co to rekord?","correct":"Wiersz tabeli","wrong":["Kolumna","Arkusz","Kolumna"]}"#,
        )
        .unwrap();
        assert_eq!(new["points"], 2);
        assert_eq!(new["options"].as_array().unwrap().len(), 3);
        assert_eq!(new["answer"], "Wiersz tabeli");
        assert!(!choice::broken(&new));
        assert!(repaired(&q, "{}").is_none());
        assert!(repaired(&q, r#"{"text":"X","correct":"A","wrong":["A"]}"#).is_none());
    }
}

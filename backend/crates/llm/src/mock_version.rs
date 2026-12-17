//! Phase 23 Stage 3 (A3): the mock's version of a material for one pupil - the class's own material
//! cut and laid out as the zalecenia ask (shorter texts, the steps of every task, fewer tasks), so
//! the list, the pupil's page and the demo show a real difference without a model.

use serde_json::{Value, json};

/// The first `n` sentences of a text.
fn first_sentences(text: &str, n: usize) -> String {
    let mut seen = 0;
    let mut stop = false;
    for (i, c) in text.char_indices() {
        if stop && c.is_whitespace() {
            seen += 1;
            if seen == n {
                return text[..i].to_string();
            }
        }
        stop = matches!(c, '.' | '!' | '?');
    }
    text.to_string()
}

fn list<'a>(v: &'a mut Value, name: &str) -> Option<&'a mut Vec<Value>> {
    v.get_mut(name).and_then(Value::as_array_mut)
}

pub(crate) fn version(kind: &str, source: &Value, needs: &[String]) -> Value {
    let has = |code: &str| needs.iter().any(|n| n == code);
    let mut v = source.clone();
    match kind {
        // Step A5: a homework's tasks - the text, the steps and the hints only.
        "homework" => {
            let tasks = source["tasks"].as_array().into_iter().flatten();
            let own: Vec<Value> = tasks
                .map(|t| {
                    let text = t["instruction"].as_str().unwrap_or_default();
                    json!({ "n": t["n"], "instruction": format!("Przeczytaj uważnie. {text}"),
                        "steps": ["Podkreśl to, o co pyta zadanie.", "Zapisz odpowiedź."],
                        "hints": [] })
                })
                .collect();
            return json!({ "tasks": own });
        }
        "note" => {
            for s in list(&mut v, "sections").into_iter().flatten() {
                if let Some(Value::String(text)) = s.get_mut("text") {
                    *text = first_sentences(text, if has("shorter_texts") { 2 } else { 4 });
                }
            }
            if let Some(r) = list(&mut v, "remember") {
                r.push(json!("Wróć do tej notatki przed następną lekcją."));
            }
        }
        "examples" => {
            for e in list(&mut v, "examples").into_iter().flatten() {
                if let Some(Value::String(text)) = e.get_mut("shows") {
                    *text = format!("Zapamiętaj: {text}");
                }
            }
            if has("shorter_texts") || has("fewer_tasks") {
                list(&mut v, "examples")
                    .into_iter()
                    .for_each(|l| l.truncate(2));
            }
        }
        "worksheet" => {
            if has("fewer_tasks")
                && let Some(tasks) = list(&mut v, "tasks")
            {
                tasks.truncate((tasks.len() / 2).clamp(3, 6));
            }
            for t in list(&mut v, "tasks").into_iter().flatten() {
                if t["steps"].as_array().is_none_or(Vec::is_empty) {
                    t["steps"] = json!([
                        "Przeczytaj polecenie.",
                        "Podkreśl to, o co pyta zadanie.",
                        "Zapisz odpowiedź pełnym zdaniem."
                    ]);
                }
                if has("more_time")
                    && let Some(m) = t["minutes"].as_u64()
                {
                    t["minutes"] = json!(m + m.div_ceil(2));
                }
            }
            // Every task had its steps and nothing else was asked: the version still differs.
            if v == *source
                && let Some(Value::String(title)) = v.get_mut("title")
            {
                title.push_str(" - krok po kroku");
            }
        }
        _ => {}
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_the_mock_cuts_and_adds_steps() {
        assert_eq!(first_sentences("A. B! C?", 2), "A. B!");
        assert_eq!(first_sentences("Bez kropki", 2), "Bez kropki");
        let source =
            json!({ "title": "K", "tasks": vec![json!({ "steps": [], "minutes": 5 }); 8] });
        let v = version(
            "worksheet",
            &source,
            &["fewer_tasks".into(), "more_time".into()],
        );
        assert_eq!(v["tasks"].as_array().unwrap().len(), 4);
        assert_eq!(v["tasks"][0]["steps"].as_array().unwrap().len(), 3);
        assert_eq!(v["tasks"][0]["minutes"], 8);
    }
}

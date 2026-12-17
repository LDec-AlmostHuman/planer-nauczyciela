//! 2026-12-15 (the sample lesson of build 060): group B of a quiz with group A's questions, word
//! for word. Asked for two groups in one answer, Bielik copies the first. Each question that only
//! repeats an earlier one (`domain::studio::groups`) is written again on its own, with everything
//! already asked to read: the same skill and points, another part of the lesson or other data.
//! The same for a question about the curriculum itself: the first run of this build asked pupils
//! what "PGF.08.4.1" means, though the prompt forbids it, and the run from the finished kit how many
//! points the quiz has and how many success criteria a pupil must meet.

use super::{material, prompts, prompts_item, repair, schemas};
use domain::generation::Usage;
use domain::studio::{MaterialTask, groups, items};
use llm::{Hint, Provider, Request, Tier};
use serde_json::{Value, json};

/// Most questions written again in one material (a test has up to 15 in a group).
const MOST: usize = 16;
/// Tries for one question; the last one may still repeat, and then the check warns.
const TRIES: usize = 4;

/// Minutes of a quiz at most, as the prompt says (10-15): Bielik wrote "45", the whole lesson, for
/// three questions.
const QUIZ_MINUTES: u64 = 15;

pub(super) fn short_quiz(content: &mut Value) {
    if content["minutes"]
        .as_u64()
        .is_some_and(|m| m > QUIZ_MINUTES)
    {
        content["minutes"] = json!(QUIZ_MINUTES);
    }
}

/// The codes of the lesson's requirements ("PGF.08.4.1"); a short one could be a word.
fn codes(task: &MaterialTask) -> Vec<&str> {
    task.proposal
        .requirements
        .iter()
        .filter_map(|r| r.code.as_deref())
        .filter(|c| c.chars().count() > 3)
        .collect()
}

/// Words of a question about the quiz or the lesson plan instead of what was taught.
const ABOUT_THE_QUIZ: [&str; 11] = [
    "kartkówk",
    "kartkówc",
    "tym sprawdzianie",
    "tego sprawdzianu",
    "kryteria sukcesu",
    "kryteriów sukcesu",
    "kryterium sukcesu",
    "zaliczyć lekcj",
    "cel lekcji",
    "cele lekcji",
    "celem lekcji",
];

/// Why a question is none for the pupils, as the request to write it again says it. "Ile punktów
/// zdobył uczeń ..." is a good task in mathematics and a filler anywhere else.
fn off_topic(task: &MaterialTask, q: &Value) -> Option<&'static str> {
    let all = items::text(q);
    if codes(task).iter().any(|c| all.contains(c)) {
        return Some(
            "pyta o kod wymagania z podstawy programowej, a uczniowie tych kodów nie znają",
        );
    }
    let text = q["text"].as_str().unwrap_or_default().to_lowercase();
    let marks = text.contains("uczeń") && (text.contains("punkt") || text.contains("pytań"));
    (ABOUT_THE_QUIZ.iter().any(|w| text.contains(w))
        || (marks && task.context.subject != "matematyka"))
        .then_some("pyta o samą kartkówkę, ocenianie albo plan lekcji, a nie o to, czego uczniowie się uczyli")
}

/// Questions to write again: the repeated ones and those that are not about the lesson's topic.
fn unfit(task: &MaterialTask, content: &Value) -> Vec<String> {
    let mut out = groups::repeated(&task.kind, content);
    for (path, q) in items::items(&task.kind, content) {
        if !out.contains(&path) && off_topic(task, q).is_some() {
            out.push(path);
        }
    }
    out
}

/// What a new question can be about: what the pupils learn to do in the lesson.
fn subjects(task: &MaterialTask) -> Vec<String> {
    let p = &task.proposal;
    p.success_criteria
        .iter()
        .cloned()
        .chain(
            p.exercises
                .iter()
                .map(|e| format!("{}: {}", e.title, e.description)),
        )
        .filter(|s| !s.trim().is_empty())
        .collect()
}

/// Another subject for each question and each try: left to itself, Bielik came back to the most
/// general question of the lesson every time.
fn focus(about: &[String], n: usize) -> String {
    if about.is_empty() {
        return String::new();
    }
    format!(
        "\n\nNowe pytanie ma sprawdzać wiedzę potrzebną do tego: {} Zapytaj o konkret, nie o ogólne kroki ani o samą lekcję.",
        about[n % about.len()]
    )
}

/// Write those questions again. One that does not work out stays as it was.
pub(super) async fn apart(
    p: &Provider,
    task: &MaterialTask,
    content: &mut Value,
    usage: &mut Usage,
) {
    if !matches!(task.kind.as_str(), "quiz" | "test") {
        return;
    }
    let about = subjects(task);
    for (n, path) in unfit(task, content).into_iter().take(MOST).enumerate() {
        let Some(mut q) = content.pointer(&path).cloned() else {
            continue;
        };
        let reason = off_topic(task, &q);
        // A calculation about the quiz itself was made up because the topic has none.
        if reason.is_some() && q["kind"] == "calc" {
            q["kind"] = json!("open");
        }
        let reason = reason
            .unwrap_or("jest w obu grupach, więc uczniowie siedzący obok siebie mają to samo");
        let choice = q["kind"] == "choice";
        let mut refused = String::new();
        for attempt in 0..TRIES {
            let req = Request {
                tier: Tier::Outline,
                system: prompts::SYSTEM.into(),
                user: format!(
                    "{}{refused}{}",
                    user(task, content, &path, &q, reason),
                    focus(&about, n + attempt)
                ),
                schema: if choice {
                    schemas::choice()
                } else {
                    schemas::twin()
                },
                max_tokens: 1_500,
                hint: Hint::StudioTwin { choice },
            };
            let Ok(c) = p.complete(&req).await else {
                return;
            };
            usage.input_tokens += c.input_tokens;
            usage.output_tokens += c.output_tokens;
            let new = if choice {
                repair::repaired(&q, &c.text)
            } else {
                answered(&q, &c.text)
            };
            let Some(new) = new else { continue };
            let asked_before = items::items(&task.kind, content)
                .iter()
                .any(|(_, other)| groups::same(other, &new));
            if !asked_before && off_topic(task, &new).is_none() {
                tracing::info!(kind = %task.kind, path, "question written again");
                if let Some(slot) = content.pointer_mut(&path) {
                    *slot = new;
                }
                break;
            }
            tracing::warn!(kind = %task.kind, path, text = %new["text"], "question refused");
            refused.push_str(&format!(
                "\n\nPytanie \"{}\" nie może być użyte: już jest w kartkówce albo nie dotyczy tematu. Zapytaj o coś innego z tej lekcji.",
                new["text"].as_str().unwrap_or_default()
            ));
        }
    }
}

fn user(task: &MaterialTask, content: &Value, path: &str, q: &Value, reason: &str) -> String {
    let asked: Vec<String> = items::items(&task.kind, content)
        .iter()
        .filter(|(other, _)| other != path)
        .filter_map(|(_, q)| q["text"].as_str())
        .map(|t| format!("- {t}"))
        .collect();
    format!(
        "{}To pytanie ze sprawdzenia wiedzy {}:\n{q}\n\n\
Napisz inne pytanie w jego miejsce: ten sam rodzaj i ta sama trudność, ale o inną część tematu tej lekcji albo z \
innymi danymi. Pytanie o treść lekcji, zrozumiałe samo w sobie, {}. Te pytania już są - nie powtarzaj ich ani nie pytaj o to samo \
innymi słowami:\n{}",
        material::head_with(task, prompts_item::RELATED_SHORT),
        reason,
        if q["kind"] == "choice" {
            "z jedną poprawną odpowiedzią (correct) i 2-3 wiarygodnymi, ale błędnymi (wrong) - krótkimi i bez liter przed nimi"
        } else {
            "z pełną odpowiedzią do klucza nauczyciela (answer)"
        },
        asked.join("\n")
    )
}

/// The question with its new words and key; its kind and points stay. `None` without either.
fn answered(q: &Value, text: &str) -> Option<Value> {
    let mut v: Value = serde_json::from_str(text).ok()?;
    super::leaked::cut(&mut v);
    let mut out = q.clone();
    for key in ["text", "answer"] {
        let new = v.get(key)?.as_str()?.trim();
        if new.is_empty() {
            return None;
        }
        out[key] = json!(new);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::{answered, short_quiz};
    use serde_json::json;

    #[test]
    fn test_a_quiz_does_not_take_the_whole_lesson() {
        for (from, to) in [(45, 15), (10, 10)] {
            let mut q = json!({ "minutes": from });
            short_quiz(&mut q);
            assert_eq!(q["minutes"], to);
        }
    }

    #[test]
    fn test_the_new_question_keeps_its_kind_and_points() {
        let q = json!({ "text": "Co to rekord?", "kind": "open", "points": 3, "options": [], "answer": "Wiersz" });
        assert_eq!(
            answered(&q, r#"{"text":"Co to pole? ","answer":"Kolumna"}"#).unwrap(),
            json!({ "text": "Co to pole?", "kind": "open", "points": 3, "options": [], "answer": "Kolumna" })
        );
        assert!(answered(&q, r#"{"text":"Co to pole?","answer":" "}"#).is_none());
        assert!(answered(&q, "{}").is_none());
    }
}

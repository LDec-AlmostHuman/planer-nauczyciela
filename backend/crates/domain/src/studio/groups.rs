//! 2026-12-15 (the sample lesson of build 060): Bielik gave both groups of a quiz the same three
//! questions, and nothing said so - pupils sitting next to each other would have had one quiz.
//! Which questions of the later groups only repeat an earlier one: the check warns about them
//! (`checks_quiz`), and the assistant writes them again before the teacher sees them.

use super::items::items;
use serde_json::Value;

/// Pointers of the questions that repeat a question of an earlier group (or of their own).
pub fn repeated(kind: &str, content: &Value) -> Vec<String> {
    let all = items(kind, content);
    all.iter()
        .enumerate()
        .filter(|(i, (_, q))| all[..*i].iter().any(|(_, earlier)| same(earlier, q)))
        .map(|(_, (path, _))| path.clone())
        .collect()
}

/// The same question: the same words, whatever the signs, the capitals and the spaces. A choice
/// question may share its words with another one ("Które zdanie jest prawdziwe?") - it is the same
/// only with the same answer too. A question without words is not compared.
pub fn same(a: &Value, b: &Value) -> bool {
    let word = |q: &Value, key: &str| bare(q.get(key).and_then(Value::as_str).unwrap_or_default());
    let text = word(a, "text");
    if text.is_empty() || text != word(b, "text") {
        return false;
    }
    let choice = |q: &Value| q.get("kind").and_then(Value::as_str) == Some("choice");
    !(choice(a) && choice(b)) || word(a, "answer") == word(b, "answer")
}

/// The words only. The signs of a calculation stay: "12 - 4" and "12 + 4" are two tasks.
fn bare(s: &str) -> String {
    s.to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || "+-*/=<>%^".contains(c)))
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn q(kind: &str, text: &str, answer: &str) -> Value {
        json!({ "kind": kind, "text": text, "answer": answer, "points": 1, "options": [] })
    }

    #[test]
    fn test_the_second_group_with_the_first_ones_questions() {
        let quiz = |b: Value| {
            json!({ "variants": [
            { "name": "A", "questions": [q("open", "Co to jest rekord?", "Wiersz"), q("calc", "Ile to 12 - 4?", "8")] },
            { "name": "B", "questions": b }] })
        };
        let twice = quiz(json!([
            q("calc", "Ile to 12 + 4?", "16"),
            q("open", "co to jest  rekord", "Jeden wiersz tabeli")
        ]));
        assert_eq!(repeated("quiz", &twice), ["/variants/1/questions/1"]);
        let fair = quiz(json!([q("open", "Co to jest pole?", "Kolumna")]));
        assert!(repeated("quiz", &fair).is_empty());
        // Questions left empty are another check's business.
        assert!(repeated("quiz", &quiz(json!([q("open", "", ""), q("open", "", "")]))).is_empty());
    }

    #[test]
    fn test_the_same_words_with_another_answer_are_another_choice_question() {
        let ask = "Które zdanie jest prawdziwe?";
        assert!(!same(
            &q("choice", ask, "Pierwsze"),
            &q("choice", ask, "Drugie")
        ));
        assert!(same(
            &q("choice", ask, "Pierwsze"),
            &q("choice", ask, "pierwsze.")
        ));
    }
}

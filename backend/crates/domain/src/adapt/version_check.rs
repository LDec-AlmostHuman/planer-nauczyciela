//! Phase 23 Stage 3, step A3 (2026-12-12): what a pupil's task must keep of the class's one. Bielik's
//! first versions had the right shape and passed every check, and still could not be used: "Przyporządkuj
//! każdemu cytatowi nazwę środka" without the quotations, and a step reading `lines': 2, `. The
//! data a task asks about (its listed items, its quotations) must still be there, and no text may
//! be a piece of JSON.

use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

/// "a) ...", "2) ...", or a line of a dashed list.
static LISTED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)(?:^|\s)(?:[a-z]|\d{1,2})\)\s|^\s*[-•–]\s").expect("listed items")
});

/// What stands in quotation marks, Polish or straight.
static QUOTED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"„([^„”"]+)[”"]|"([^"]+)""#).expect("quotations"));

/// A field of the answer written into a text: `Hints: []`, `lines': 2, `, `answer: `. A sentence
/// of an English lesson ("Answer: I am.") is not one.
static STRAY: LazyLock<Regex> = LazyLock::new(|| {
    let fields = "(?:instruction|steps|hints|answer|lines|minutes|points|part|kind|sections|terms|\
remember|examples|situation|analysis|shows)";
    // And a list closed or continued inside a sentence: `...krajobrazie.','Zapisz...']},"`.
    Regex::new(&format!(
        r#"^["'\s]*(?i:{fields})(?:["']\s*:|\s*:\s*[\[{{])|^{fields}\s*:\s*$|[.!?]["'],["']|["']\s*\]\s*[,}}\]]"#
    ))
    .expect("stray fields")
});

/// Words only, so a quotation is found with other marks, slashes or line breaks around it.
fn words(s: &str) -> String {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

fn lines(v: &Value) -> String {
    v.as_array()
        .into_iter()
        .flatten()
        .map(text)
        .collect::<Vec<_>>()
        .join("\n")
}

/// The first text of `v` that is a piece of JSON.
pub fn stray(v: &Value) -> Option<&str> {
    match v {
        Value::String(s) => STRAY.is_match(s).then_some(s.as_str()),
        Value::Array(a) => a.iter().find_map(stray),
        Value::Object(o) => o.values().find_map(stray),
        _ => None,
    }
}

/// The pupil's task still has what the class's one asks about: at least half of its listed items
/// and of its quotations, and an answer in the teacher's key. The reason is in Polish, for the
/// next attempt's prompt.
pub fn task_kept(source: &Value, own: &Value) -> Result<(), String> {
    let (was, now) = (text(&source["instruction"]), text(&own["instruction"]));
    if now.trim().is_empty() {
        return Err("zadanie nie ma polecenia (instruction)".into());
    }
    if !text(&source["answer"]).trim().is_empty() && text(&own["answer"]).trim().is_empty() {
        return Err("zadanie nie ma odpowiedzi (answer)".into());
    }
    let all = format!("{now}\n{}\n{}", lines(&own["steps"]), lines(&own["hints"]));
    // A list of two or three questions may have become the steps; a longer one is the task's data.
    let listed = LISTED.find_iter(was).count();
    let steps = own["steps"].as_array().map_or(0, Vec::len);
    let has = LISTED.find_iter(&all).count() + if listed <= 3 { steps } else { 0 };
    if listed >= 2 && has < listed.div_ceil(2) {
        return Err(format!(
            "polecenie klasy wylicza {listed} elementów (a, b, c albo 1, 2, 3), a w poleceniu ucznia ich nie ma - \
przepisz je do instruction"
        ));
    }
    quotes_kept(was, &all)
}

/// How many words in a row of the key, said in a step or a hint, give the answer away.
const GIVEN_AWAY: usize = 6;

/// The steps and the hints lead to the answer without saying it: no run of the key's words that
/// the class's task does not say to the pupil itself. A worked example shows its solution.
pub fn answer_hidden(source: &Value, own: &Value) -> Result<(), String> {
    if source["kind"] == "worked" {
        return Ok(());
    }
    let said = words(&format!(
        "{}\n{}\n{}",
        text(&source["instruction"]),
        lines(&source["steps"]),
        lines(&source["hints"])
    ));
    let key = words(&format!(
        "{}\n{}",
        text(&source["answer"]),
        text(&own["answer"])
    ));
    let key = format!(" {key} ");
    let shown = [&own["steps"], &own["hints"]];
    for s in shown.iter().filter_map(|v| v.as_array()).flatten() {
        let s = words(text(s));
        let w: Vec<&str> = s.split(' ').collect();
        if let Some(run) = w
            .windows(GIVEN_AWAY)
            .map(|r| r.join(" "))
            .find(|r| key.contains(&format!(" {r} ")) && !said.contains(r.as_str()))
        {
            return Err(format!(
                "krok albo podpowiedź zdradza odpowiedź („{run}”) - napisz, co zrobić, bez wyniku"
            ));
        }
    }
    Ok(())
}

/// At least half of the quotations of `was` are in `now`, whatever marks stand around them.
pub fn quotes_kept(was: &str, now: &str) -> Result<(), String> {
    let now = format!(" {} ", words(now));
    let quoted: Vec<String> = QUOTED
        .captures_iter(was)
        .filter_map(|c| c.get(1).or_else(|| c.get(2)))
        .map(|m| words(m.as_str()))
        .filter(|w| !w.is_empty())
        .collect();
    let kept = quoted
        .iter()
        .filter(|q| now.contains(&format!(" {q} ")))
        .count();
    if kept < quoted.len().div_ceil(2) {
        return Err(format!(
            "materiał klasy ma tu cytaty lub przykłady w cudzysłowie ({}), a w wersji ucznia zostało ich {kept} - \
przepisz je dokładnie",
            quoted.len()
        ));
    }
    Ok(())
}

/// A section's text is there and ends with a sentence: a length limit held by a local grammar cuts
/// a longer one in the middle of a word.
pub fn whole_text(own: &Value) -> Result<(), String> {
    let s = text(&own["text"]).trim_end_matches([' ', '\n', '"', '”', ')', '*']);
    match s.chars().last() {
        None => Err("część notatki nie ma treści (text)".into()),
        Some('.' | '!' | '?' | '…' | ':') => Ok(()),
        Some(_) => {
            Err("text urywa się w połowie zdania - napisz krócej i skończ zdanie kropką".into())
        }
    }
}

/// The case study keeps its data: a table of the class's with rows under its heading has some here.
pub fn table_kept(source: &Value, own: &Value) -> Result<(), String> {
    let rows = |v: &Value| v["table"].as_array().map_or(0, Vec::len);
    if rows(source) >= 2 && rows(own) < 2 {
        return Err(
            "tabela studium przypadku (table) ma tylko nagłówek - przepisz jej dane".into(),
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn task(instruction: &str, steps: &[&str]) -> Value {
        json!({ "instruction": instruction, "steps": steps, "hints": [], "answer": "A" })
    }

    #[test]
    fn test_a_task_keeps_the_data_it_asks_about() {
        let class = task(
            "Przyporządkuj każdemu cytatowi nazwę środka.\na) „Panno Święta, co Jasnej bronisz \
Częstochowy”\nb) „gryka jak śnieg biała”\nc) „nad błękitnym Niemnem”\nd) „rumieńcem dzięcielina pała”",
            &[],
        );
        let lost = task("Przyporządkuj każdemu cytatowi nazwę środka.", &["Krok"; 4]);
        assert!(task_kept(&class, &lost).unwrap_err().contains("4"));
        // Fewer of them, with other marks and a line broken elsewhere, is still the task.
        let fewer = task(
            "Nazwij środek: 1) \"Gryka jak śnieg / biała\", 2) \"nad błękitnym Niemnem\"",
            &[],
        );
        assert_eq!(task_kept(&class, &fewer), Ok(()));
        let no_quotes = task(
            "Nazwij środek: a) pierwszy b) drugi c) trzeci d) czwarty",
            &[],
        );
        assert!(
            task_kept(&class, &no_quotes)
                .unwrap_err()
                .contains("cytaty")
        );
    }

    #[test]
    fn test_a_short_list_of_questions_may_become_the_steps() {
        let class = task(
            "Zapisz: 1) dwóch adresatów, 2) trzy miejsca, 3) prośbę poety.",
            &[],
        );
        let own = task(
            "Odpowiedz na pytania z kroków.",
            &["Kto jest adresatem?", "Jakie to miejsca?"],
        );
        assert_eq!(task_kept(&class, &own), Ok(()));
        assert!(task_kept(&class, &task("Odpowiedz na pytania.", &[])).is_err());
        assert_eq!(task_kept(&task("Wypisz epitety.", &[]), &own), Ok(()));
        let mut no_answer = own.clone();
        no_answer["answer"] = json!(" ");
        assert!(task_kept(&class, &no_answer).is_err());
    }

    #[test]
    fn test_a_piece_of_json_is_found_in_a_text() {
        for s in [
            "Hints: []",
            "answer: ",
            "lines': 2, ",
            "\"steps\": [",
            "Co to mówi o krajobrazie.','Zapisz odpowiedź.']},",
        ] {
            let v = json!({ "tasks": [{ "steps": ["Przeczytaj wers.", s] }] });
            assert_eq!(stray(&v), Some(s));
        }
        for s in [
            "Krok 1: znajdź adresata.",
            "Answer: I am.",
            "Part B: reading",
            "Wołacz (\"Litwo\", \"Ojczyzno\") i wykrzyknik.",
            "Say \"Hello!\", \"Good morning!\" [x]",
        ] {
            assert_eq!(stray(&json!([s])), None, "{s}");
        }
    }

    #[test]
    fn test_the_steps_do_not_give_the_answer_away() {
        let mut class = task(
            "Wypisz podobieństwo. Użyj słów: dom, ogród, las, rzeka, pole, łąka.",
            &[],
        );
        class["kind"] = json!("independent");
        class["answer"] = json!(
            "Tęsknota emigranta za utraconym krajem i jego idealizacja; dom, ogród, las, rzeka, pole, łąka."
        );
        let own = |step: &str| json!({ "instruction": "Wypisz.", "steps": [step], "answer": "A" });
        let told = own("Zapisz: tęsknota emigranta za utraconym krajem i jego idealizacja.");
        assert!(
            answer_hidden(&class, &told)
                .unwrap_err()
                .contains("tęsknota emigranta")
        );
        for ok in [
            "Znajdź, co emigrant czuje do kraju.",
            "Sprawdź słowa: dom, ogród, las, rzeka, pole, łąka.",
        ] {
            assert_eq!(answer_hidden(&class, &own(ok)), Ok(()), "{ok}");
        }
        class["kind"] = json!("worked");
        assert_eq!(
            answer_hidden(&class, &told),
            Ok(()),
            "a worked example shows it"
        );
    }

    #[test]
    fn test_a_section_ends_with_a_sentence() {
        for (s, ok) in [
            ("Poeta tęskni.", true),
            ("Mówi: „Litwo!”", true),
            ("Poeta tęskni, a matka of", false),
            (" ", false),
        ] {
            assert_eq!(whole_text(&json!({ "text": s })).is_ok(), ok, "{s}");
        }
    }

    #[test]
    fn test_a_table_keeps_its_rows() {
        let t = |n: usize| json!({ "table": vec![json!(["a", "b"]); n] });
        assert!(table_kept(&t(5), &t(1)).is_err());
        assert_eq!(table_kept(&t(5), &t(3)), Ok(()));
        assert_eq!(table_kept(&t(0), &t(0)), Ok(()));
    }
}

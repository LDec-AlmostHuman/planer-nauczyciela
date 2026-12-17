//! Step A5 (2026-12-12): a pupil's version of a graded task may not say its answer. Bielik's first tests
//! passed the check of a long run of words (`version_check::answer_hidden`) and still gave it away: the
//! key's own examples in a step ("np. nieszczęśliwa miłość, samotność, bunt") and, of a matching
//! task, each term led to its definition. Here: the key's words the class's task does not say, the
//! key's numbers, the right option, and a step that joins a pair of the key.

use super::task_version::OwnTask;
use regex::Regex;
use serde_json::Value;
use std::collections::BTreeSet;
use std::sync::LazyLock;

static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+(?:[.,]\d+)?").expect("numbers"));

/// "a-2", "B – 3", "c: 1" - a key of a matching task.
static PAIR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b([A-Za-z])\s*[-–—:=]\s*(\d{1,2})\b").expect("pairs"));

/// "a) ", "2) " before an item of a list in the text.
static ITEM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|\s)([A-Za-z]|\d{1,2})[).]\s").expect("items"));

/// The numbers of a text, "2,5" as "2.5".
pub(super) fn numbers(s: &str) -> BTreeSet<String> {
    NUMBER
        .find_iter(s)
        .map(|m| m.as_str().replace(',', "."))
        .collect()
}

/// Words of four letters and more that say nothing of an answer.
const COMMON: [&str; 16] = [
    "przez", "jest", "oraz", "tylko", "jako", "staje", "albo", "który", "która", "które", "przed",
    "przy", "tego", "jego", "może", "czyli",
];

/// The beginnings of the words that mean something (four letters and more), without the ending and
/// Polish marks: "wierzeń" and "wierzeniach", "wiara" and "wiarę" are the same.
fn stems(s: &str) -> BTreeSet<String> {
    s.to_lowercase()
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| w.chars().count() >= 4 && !COMMON.contains(w))
        .map(|w| {
            w.chars()
                .take((w.chars().count() - 1).clamp(4, 5))
                .map(|c| match c {
                    'ą' => 'a',
                    'ć' => 'c',
                    'ę' => 'e',
                    'ł' => 'l',
                    'ń' => 'n',
                    'ó' => 'o',
                    'ś' => 's',
                    'ź' | 'ż' => 'z',
                    c => c,
                })
                .collect()
        })
        .collect()
}

/// One of `set` is the same word as `w` in another form: "rozum" and "rozumowe".
fn has(set: &BTreeSet<String>, w: &str) -> bool {
    set.iter()
        .any(|s| s.starts_with(w) || w.starts_with(s.as_str()))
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

/// The items of the lists in a text: "a" -> "ludowość,".
fn items(s: &str) -> Vec<(String, String)> {
    let all: Vec<_> = ITEM.captures_iter(s).collect();
    all.iter()
        .enumerate()
        .map(|(i, c)| {
            let from = c.get(0).map_or(0, |m| m.end());
            let to = all
                .get(i + 1)
                .and_then(|n| n.get(0))
                .map_or(s.len(), |m| m.start());
            // "c) orientalizm. Definicje: 1) ...": the next list's heading is not the item.
            let item = s[from..to].split(". ").next().unwrap_or_default();
            (c[1].to_lowercase(), item.to_string())
        })
        .collect()
}

/// A step that names one term of the key's pairs together with what it goes with.
fn joins_a_pair(source: &Value, shown: &[&String]) -> bool {
    let pairs: Vec<(String, String)> = PAIR
        .captures_iter(text(&source["answer"]))
        .map(|c| (c[1].to_lowercase(), c[2].to_string()))
        .collect();
    if pairs.len() < 2 {
        return false;
    }
    let list = items(text(&source["instruction"]));
    let of = |name: &str| {
        list.iter()
            .find(|(n, _)| n == name)
            .map_or_else(BTreeSet::new, |(_, t)| stems(t))
    };
    let both: Vec<(BTreeSet<String>, BTreeSet<String>)> =
        pairs.iter().map(|(a, b)| (of(a), of(b))).collect();
    shown.iter().any(|s| {
        let said = stems(s);
        let names = |set: &BTreeSet<String>| set.iter().any(|w| has(&said, w));
        // A step that repeats the whole list of terms joins nothing.
        let terms: Vec<_> = both.iter().filter(|(a, _)| names(a)).collect();
        terms.len() == 1 && names(&terms[0].1)
    })
}

/// The steps, the hints and the new words of the task do not say the answer of `source` (its key
/// in `answer`). The reason is in Polish, for the next attempt's prompt.
pub(super) fn key_hidden(source: &Value, own: &OwnTask) -> Result<(), String> {
    if source["kind"] == "worked" {
        return Ok(());
    }
    let answer = text(&source["answer"]).trim();
    let class = format!(
        "{}\n{}\n{}",
        text(&source["instruction"]),
        lines(&source["steps"]),
        lines(&source["hints"])
    );
    let shown: Vec<&String> = own.steps.iter().chain(&own.hints).collect();
    let all = format!(
        "{}\n{}",
        own.instruction,
        shown
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    );
    let told = |what: &str| {
        Err(format!(
            "treść, krok albo podpowiedź podaje odpowiedź ({what}) - napisz, co zrobić, bez wyniku i bez przykładów \
z klucza"
        ))
    };
    if source["kind"] == "choice" {
        let option = answer
            .split_once([')', '.'])
            .filter(|(l, _)| l.chars().count() == 1)
            .map_or(answer, |(_, rest)| rest)
            .trim()
            .to_lowercase();
        let said = |s: &str| s.to_lowercase().contains(&option);
        if option.chars().count() > 2 && said(&all) && !said(&class) {
            return told(&option);
        }
        return Ok(());
    }
    if joins_a_pair(source, &shown) {
        return Err(
            "krok dopasowuje element do jego pary - nie pisz, co do czego pasuje ani jak to poznać"
                .into(),
        );
    }
    // Letters and numbers of a matching key are labels, not numbers.
    let labels = PAIR.is_match(answer);
    let (was, now) = (numbers(&class), numbers(&all));
    if !labels && let Some(n) = numbers(answer).difference(&was).find(|n| now.contains(*n)) {
        // "3 przykłady" of a list "1. ... 2. ... 3." is not the answer; a year or a result is.
        if source["kind"] == "calc" || n.len() > 1 {
            return told(n);
        }
    }
    let (was, now) = (stems(&class), stems(&all));
    let new: Vec<String> = stems(answer)
        .into_iter()
        .filter(|w| !has(&was, w))
        .collect();
    let found = new.iter().filter(|w| has(&now, w)).count();
    if found * 5 >= new.len() * 2 && (found >= 2 || (found == 1 && new.len() == 1)) {
        return told("słowa z klucza");
    }
    Ok(())
}

/// Straight marks of a model's answer as Polish ones, when the class's task is Polish.
pub(super) fn polish_quotes(source: &Value, s: &str) -> String {
    static STRAIGHT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(^|[\s(\[,])(?:"([^"\n]+)"|'([^'\n]+)')"#).expect("straight quotes")
    });
    // A task of an English lesson keeps its own marks.
    let class = text(&source["instruction"]);
    let polish = class.chars().any(|c| "„ąćęłńśźżĄĆĘŁŃŚŹŻ".contains(c));
    if !polish || class.contains(['"', '“']) {
        return s.to_string();
    }
    STRAIGHT
        .replace_all(s, |c: &regex::Captures| {
            let inside = c.get(2).or_else(|| c.get(3)).map_or("", |m| m.as_str());
            format!("{}„{inside}”", &c[1])
        })
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn class(kind: &str, instruction: &str, answer: &str) -> Value {
        json!({ "kind": kind, "instruction": instruction, "steps": [], "hints": [], "answer": answer })
    }

    fn own(instruction: &str, steps: &[&str]) -> OwnTask {
        OwnTask {
            n: 1,
            instruction: instruction.into(),
            steps: steps.iter().map(ToString::to_string).collect(),
            hints: vec![],
        }
    }

    #[test]
    fn test_the_keys_own_words_are_not_said() {
        let c = class(
            "open",
            "Scharakteryzuj bohatera romantycznego. Uwzględnij trzy cechy.",
            "Np. Gustaw z IV cz. Dziadów: nieszczęśliwa miłość, samotność, bunt przeciw światu rozumu.",
        );
        let ok = own(
            "Opisz bohatera romantycznego. Podaj trzy cechy.",
            &["Wybierz utwór.", "Wypisz trzy cechy bohatera."],
        );
        assert_eq!(key_hidden(&c, &ok), Ok(()));
        // Bielik, 2026-12-12.
        let told = own(
            &ok.instruction,
            &["Wypisz trzy cechy bohatera (np. nieszczęśliwa miłość, samotność, bunt)."],
        );
        assert!(key_hidden(&c, &told).unwrap_err().contains("klucza"));
        let two = class(
            "open",
            "„Czucie i wiara silniej mówi do mnie / Niż mędrca szkiełko i oko”. Wyjaśnij, jakie dwa sposoby poznawania świata \
przeciwstawia podmiot liryczny.",
            "Poznanie rozumowe, naukowe (szkiełko i oko) i poznanie przez uczucie i wiarę; podmiot staje po stronie uczucia.",
        );
        let half = own(
            text(&two["instruction"]),
            &["Znajdź dwa sposoby (uczucie/wiara i rozum/nauka)."],
        );
        assert!(key_hidden(&two, &half).is_err());
        let year = class(
            "open",
            "W którym roku ukazały się „Ballady i romanse”?",
            "1822",
        );
        assert!(key_hidden(&year, &own("Podaj rok wydania.", &["Było to w 1822 roku."])).is_err());
        assert!(key_hidden(&year, &own("Podaj rok wydania.", &["Podaj 1 liczbę."])).is_ok());
    }

    #[test]
    fn test_a_matching_task_is_not_matched_for_the_pupil() {
        let text = "Przyporządkuj pojęcia do definicji: a) ludowość, b) frenezja, c) orientalizm. Definicje: 1) fascynacja kulturą \
Wschodu, 2) sięganie do wierzeń i podań ludu, 3) nagromadzenie grozy i okrucieństwa.";
        let c = class("open", text, "a-2, b-3, c-1");
        let ok = own(
            text,
            &[
                "Przeczytaj pojęcia: ludowość, frenezja, orientalizm.",
                "Przeczytaj definicje: 1) fascynacja kulturą Wschodu, 2) sięganie do wierzeń i podań ludu, 3) nagromadzenie grozy i okrucieństwa.",
                "Przy każdej literze zapisz numer definicji.",
            ],
        );
        assert_eq!(key_hidden(&c, &ok), Ok(()));
        let told = own(
            text,
            &[
                "Dopasuj pojęcie 'ludowość' do definicji, która mówi o wierzeniach i podaniach ludu.",
            ],
        );
        assert!(key_hidden(&c, &told).unwrap_err().contains("pary"));
    }

    #[test]
    fn test_polish_quotes_where_the_class_has_them() {
        let c = class("open", "Przeczytaj „Dziady”.", "");
        assert_eq!(
            polish_quotes(&c, "Tom 'Ballady' i \"Pan Tadeusz\", don't"),
            "Tom „Ballady” i „Pan Tadeusz”, don't"
        );
        let en = class("open", "Read the text.", "");
        assert_eq!(polish_quotes(&en, "Say \"yes\""), "Say \"yes\"");
    }
}

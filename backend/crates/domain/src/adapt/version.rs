//! Step A3 (the user, 2026-12-12: "one version per pupil"): a pupil's own version of a lesson's
//! study set - Notatka, Przykłady, Karta pracy and Powtórka with "Sprawdź, co potrafisz". The
//! presentation and the animation stay the class's. The gateway gets the materials and what helps
//! the pupil - never a register number or a name.

use super::profile::Choices;
use super::version_check::{answer_hidden, stray, table_kept, task_kept};
use crate::generation::Usage;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The study set: the kinds a pupil's version is made of, in the order they are made.
pub const STUDY_KINDS: [&str; 4] = ["note", "examples", "worksheet", "exit_ticket"];

/// Needs the lesson page or a test meets without another text: the size of the letters, the time.
const NOT_IN_TEXT: [&str; 2] = ["large_print", "more_time"];

/// Whether a profile asks for a version of its own: a need that changes the text, or a note. A
/// pupil with larger print only gets the class's lesson in larger letters.
pub fn wants_version(needs: &[String], note: &str) -> bool {
    !note.trim().is_empty() || needs.iter().any(|n| !NOT_IN_TEXT.contains(&n.as_str()))
}

/// The study set of a lesson's materials as `[{kind, content}]` with the teacher's fields (the
/// answers make the version's own key); `None` when the lesson has none of it.
pub fn study_set<'a>(materials: impl IntoIterator<Item = (&'a str, &'a Value)>) -> Option<Value> {
    let all: Vec<(&str, &Value)> = materials.into_iter().collect();
    let items: Vec<Value> = STUDY_KINDS
        .iter()
        .filter_map(|k| all.iter().find(|(kind, _)| kind == k))
        .map(|(kind, content)| json!({ "kind": kind, "content": content }))
        .collect();
    (!items.is_empty()).then_some(Value::Array(items))
}

/// A material of a `[{kind, content}]` list.
pub fn of_kind<'a>(list: &'a Value, kind: &str) -> Option<&'a Value> {
    list.as_array()?
        .iter()
        .find(|m| m["kind"] == kind)
        .map(|m| &m["content"])
}

/// The kinds of a `[{kind, content}]` list, in its order.
pub fn kinds(list: &Value) -> Vec<String> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| m["kind"].as_str().map(String::from))
        .collect()
}

/// The lesson a signed-in pupil sees: the class's shared materials with the pupil's own in the
/// place of theirs, and without the class-wide "W prostym języku" - the pupil has a version made
/// for them.
pub fn with_version(shared: &Value, own: &Value) -> Value {
    let items = shared
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["kind"] != "adapted")
        .map(|m| {
            let kind = m["kind"].as_str().unwrap_or_default();
            match of_kind(own, kind) {
                Some(content) => {
                    json!({ "kind": kind, "content": crate::studio::pupil::view(kind, content) })
                }
                None => m.clone(),
            }
        })
        .collect();
    Value::Array(items)
}

/// The lesson, as the prompt says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionLesson {
    /// Subject (name).
    pub subject: String,
    /// School and grade, e.g. "liceum ogólnokształcące, klasa 4".
    pub class: String,
    /// The pupils' age and level (`catalog::pl::pupils_stage`).
    #[serde(default)]
    pub stage: String,
    /// Topic.
    pub topic: String,
}

/// What helps the pupil.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionNeeds {
    /// The teacher's zalecenia (codes of `profile::NEEDS`).
    #[serde(default)]
    pub needs: Vec<String>,
    /// The teacher's note (PII-scrubbed).
    #[serde(default)]
    pub note: String,
    /// The pupil's own "Jak chcesz się uczyć?", once chosen.
    #[serde(default)]
    pub choices: Option<Choices>,
}

impl VersionNeeds {
    /// A zalecenie is ticked.
    pub fn has(&self, code: &str) -> bool {
        self.needs.iter().any(|n| n == code)
    }
}

/// One material of one pupil's version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionTask {
    /// The lesson.
    pub lesson: VersionLesson,
    /// Kind of material (one of `STUDY_KINDS`).
    pub kind: String,
    /// The class's material, with its answers.
    pub source: Value,
    /// What helps the pupil.
    pub pupil: VersionNeeds,
}

/// The pupil's material.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionResult {
    /// Content of the kind's shape.
    pub content: Value,
    /// Tokens.
    pub usage: Usage,
}

/// A pupil of a chat prompt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackPupil {
    /// The version's field in the answer ("wersja_3f2a91c0") - no register number.
    pub code: String,
    /// What helps the pupil.
    pub pupil: VersionNeeds,
}

/// Several pupils' versions of one lesson in one prompt for the teacher's own chat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionPack {
    /// The lesson.
    pub lesson: VersionLesson,
    /// The class's study set: `[{kind, content}]`.
    pub study: Value,
    /// The pupils.
    pub pupils: Vec<PackPupil>,
}

fn len(v: &Value, list: &str) -> usize {
    v[list].as_array().map_or(0, Vec::len)
}

/// How many tasks a pupil's worksheet has: all of the class's, or - "mniej zadań naraz" - about
/// half, at least three.
pub fn task_range(source: &Value, fewer: bool) -> (usize, usize) {
    let n = len(source, "tasks").max(1);
    if fewer {
        (n.min(3), (n / 2).clamp(3, 6).min(n))
    } else {
        (n, n)
    }
}

/// What the kind's own check cannot know (it runs first): the version keeps enough of the class's
/// material, and is not the class's material sent back unchanged.
pub fn check_version(kind: &str, source: &Value, content: &Value) -> Result<(), String> {
    let (list, least) = match kind {
        "worksheet" => ("tasks", len(source, "tasks").min(3)),
        "note" => ("sections", len(source, "sections").min(2)),
        "examples" => ("examples", len(source, "examples").min(2)),
        _ => return Ok(()),
    };
    let got = len(content, list);
    if got < least {
        return Err(format!("{kind}: {got} {list}, at least {least} expected"));
    }
    if content == source {
        return Err(format!("{kind}: the same as the class's material"));
    }
    // 2026-12-12 (Bielik): right in shape, without the data the tasks ask about.
    if let Some(t) = stray(content) {
        return Err(format!("{kind}: pole JSON wpisane w tekst ({t:?})"));
    }
    match kind {
        // Task by task when none was left out; "mniej zadań naraz" may also put them in a new order.
        "worksheet" if got == len(source, "tasks") => source["tasks"]
            .as_array()
            .into_iter()
            .flatten()
            .zip(content["tasks"].as_array().into_iter().flatten())
            .enumerate()
            .try_for_each(|(i, (was, now))| {
                task_kept(was, now)
                    .and_then(|()| answer_hidden(was, now))
                    .map_err(|e| format!("zadanie {}: {e}", i + 1))
            }),
        "examples" => table_kept(&source["case_study"], &content["case_study"]),
        _ => Ok(()),
    }
}

/// `want` of `n` items, evenly spread and in their order: the first (easiest) one always, and
/// something of every part of a worksheet.
pub fn spread(n: usize, want: usize) -> Vec<usize> {
    let want = want.clamp(1, n.max(1));
    (0..want.min(n)).map(|i| i * n / want).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(codes: &[&str]) -> Vec<String> {
        codes.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn test_only_needs_that_change_the_text_ask_for_a_version() {
        assert!(!wants_version(&[], "  "));
        assert!(!wants_version(&v(&["large_print", "more_time"]), ""));
        assert!(wants_version(&v(&["large_print", "shorter_texts"]), ""));
        assert!(wants_version(&[], "lubi przykłady ze sportu"));
    }

    #[test]
    fn test_the_study_set_keeps_its_order_and_the_answers() {
        let (sheet, note, slides) = (
            json!({ "tasks": [{ "answer": "A" }] }),
            json!({ "title": "N" }),
            json!({ "slides": [] }),
        );
        let set = study_set([
            ("worksheet", &sheet),
            ("presentation", &slides),
            ("note", &note),
        ])
        .unwrap();
        assert_eq!(kinds(&set), ["note", "worksheet"]);
        assert_eq!(of_kind(&set, "worksheet"), Some(&sheet));
        assert_eq!(study_set([("presentation", &slides)]), None);
    }

    #[test]
    fn test_the_pupils_lesson_has_their_version_without_the_answers() {
        let shared = json!([
            { "kind": "note", "content": { "title": "klasa" } },
            { "kind": "worksheet", "content": { "tasks": [{ "instruction": "klasa" }] } },
            { "kind": "presentation", "content": { "slides": [] } },
            { "kind": "adapted", "content": { "title": "prosto" } },
        ]);
        let own = json!([
            { "kind": "worksheet", "content": { "tasks": [{ "instruction": "moja", "answer": "sekret" }] } },
        ]);
        let got = with_version(&shared, &own);
        assert_eq!(kinds(&got), ["note", "worksheet", "presentation"]);
        assert_eq!(of_kind(&got, "note").unwrap()["title"], "klasa");
        assert_eq!(
            of_kind(&got, "worksheet"),
            Some(&json!({ "tasks": [{ "instruction": "moja" }] }))
        );
    }

    #[test]
    fn test_a_version_keeps_enough_and_differs() {
        let tasks = |n: usize| json!({ "tasks": vec![json!({}); n] });
        assert_eq!(task_range(&tasks(10), true), (3, 5));
        assert_eq!(task_range(&tasks(10), false), (10, 10));
        assert_eq!(task_range(&tasks(2), true), (2, 2));
        assert!(check_version("worksheet", &tasks(10), &tasks(3)).is_ok());
        assert!(check_version("worksheet", &tasks(10), &tasks(2)).is_err());
        assert!(check_version("worksheet", &tasks(4), &tasks(4)).is_err());
        assert!(check_version("exit_ticket", &json!({}), &json!({})).is_ok());
        assert_eq!(spread(10, 5), [0, 2, 4, 6, 8]);
        assert_eq!(spread(7, 3), [0, 2, 4]);
        assert_eq!((spread(2, 5), spread(0, 3)), (vec![0, 1], vec![]));
    }
}

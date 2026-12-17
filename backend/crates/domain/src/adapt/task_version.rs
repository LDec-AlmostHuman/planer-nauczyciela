//! Phase 23 Stage 3, step A5 (the user, 2026-12-12: "each pupil with a profile gets the same tasks
//! and goals in adapted form"): the tasks of a homework or a test reworded for one pupil. Only the
//! text, the steps and the hints change; the kind, the points, the options and the key are the
//! class's, so the automatic check and the maximum are the same for everyone.

use super::task_key::{key_hidden, numbers, polish_quotes};
use super::version::VersionNeeds;
use super::version::{PackPupil, VersionLesson, of_kind, wants_version};
use super::version_check::{answer_hidden, stray, task_kept};
use crate::homework::task::{KeyItem, Task};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// The kind of a homework's version, where a lesson's has "note" or "worksheet".
pub const KIND: &str = "homework";

/// Longest text of a task (as `homework::task::validate`).
const TEXT_CHARS: usize = 4_000;

/// What a pupil's version says instead of the class's task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnTask {
    /// The task's number.
    pub n: u16,
    /// The task.
    pub instruction: String,
    /// Steps.
    #[serde(default)]
    pub steps: Vec<String>,
    /// Hints (none in a test that has none).
    #[serde(default)]
    pub hints: Vec<String>,
}

/// Whether a profile asks for tasks of its own ("więcej czasu" is the clock's, larger print the page's).
pub fn wants_tasks(needs: &[String], note: &str) -> bool {
    wants_version(needs, note)
}

/// Minutes suggested on top of a time limit: half of it, to the next 5.
pub fn suggested_extra(minutes: i16) -> i16 {
    let half = (minutes.max(0) + 1) / 2;
    (half + 4) / 5 * 5
}

/// The class's tasks `only` as a version is made from them, with the key.
pub fn source(tasks: &[Task], key: &[KeyItem], test: bool, only: &[u16]) -> Value {
    let list: Vec<Value> = tasks
        .iter()
        .filter(|t| only.contains(&t.n))
        .map(|t| {
            let k = key.iter().find(|k| k.n == t.n);
            // A test's key may say only "A": the checks and the model need the option itself.
            let option = k.and_then(|k| k.correct).and_then(|i| t.options.get(i));
            let mut answer = k.map_or_else(String::new, |k| k.answer.clone());
            if let Some(o) = option.filter(|o| !answer.contains(o.as_str())) {
                answer = format!("{answer}) {o}")
                    .trim_start_matches([')', ' '])
                    .to_string();
            }
            json!({ "n": t.n, "kind": if t.kind == "example" { "worked" } else { t.kind.as_str() },
                "instruction": t.text, "options": t.options, "steps": t.steps, "hints": t.hints,
                "answer": answer })
        })
        .collect();
    json!({ "test": test, "tasks": list })
}

/// The tasks made so far, from a version's stored materials.
pub fn own_tasks(materials: &Value) -> Vec<OwnTask> {
    of_kind(materials, KIND).map(of_content).unwrap_or_default()
}

/// The tasks of one answer (`{tasks: [...]}`).
pub fn of_content(content: &Value) -> Vec<OwnTask> {
    serde_json::from_value(content["tasks"].clone()).unwrap_or_default()
}

/// The stored materials of these tasks.
pub fn materials(own: &[OwnTask]) -> Value {
    json!([{ "kind": KIND, "content": { "tasks": own } }])
}

/// The numbers of the class's tasks the version does not have yet.
pub fn missing(tasks: &[Task], own: &[OwnTask]) -> Vec<u16> {
    tasks
        .iter()
        .map(|t| t.n)
        .filter(|n| !own.iter().any(|o| o.n == *n))
        .collect()
}

/// `own` with more tasks (a newer one takes the place of the same number's).
pub fn merge(own: &[OwnTask], more: Vec<OwnTask>) -> Vec<OwnTask> {
    let mut all: Vec<OwnTask> = own
        .iter()
        .filter(|o| !more.iter().any(|m| m.n == o.n))
        .cloned()
        .collect();
    all.extend(more);
    all.sort_by_key(|o| o.n);
    all
}

/// The tasks the pupil gets: the class's, with the version's words.
pub fn apply(tasks: &[Task], own: &[OwnTask]) -> Vec<Task> {
    tasks
        .iter()
        .map(|t| match own.iter().find(|o| o.n == t.n) {
            Some(o) => Task {
                text: o.instruction.clone(),
                steps: o.steps.clone(),
                hints: o.hints.clone(),
                ..t.clone()
            },
            None => t.clone(),
        })
        .collect()
}

/// The teacher changed the class's tasks: the version keeps those made from a task (with its key)
/// that is still there, under its number now.
pub fn still_valid(
    was: (&[Task], &[KeyItem]),
    now: (&[Task], &[KeyItem]),
    own: &[OwnTask],
) -> Vec<OwnTask> {
    let key = |items: &[KeyItem], n: u16| {
        items
            .iter()
            .find(|k| k.n == n)
            .map(|k| (k.answer.clone(), k.correct))
    };
    let mut used = BTreeSet::new();
    now.0
        .iter()
        .filter_map(|t| {
            let old = was.0.iter().find(|o| {
                !used.contains(&o.n)
                    && Task {
                        n: t.n,
                        ..(*o).clone()
                    } == *t
                    && key(was.1, o.n) == key(now.1, t.n)
            })?;
            used.insert(old.n);
            let mine = own.iter().find(|o| o.n == old.n)?;
            Some(OwnTask {
                n: t.n,
                ..mine.clone()
            })
        })
        .collect()
}

/// A worked example is read, not solved: its steps are the solution. A test has no
/// hints, the page numbers the steps itself, and quotations have the class's marks.
pub fn tidy(source: &Value, test: bool, mut own: OwnTask) -> OwnTask {
    if test {
        own.hints.clear();
    }
    if source["kind"] == "worked" && own.steps.is_empty() {
        own.steps = serde_json::from_value(source["steps"].clone()).unwrap_or_default();
    }
    own.instruction = polish_quotes(source, &own.instruction);
    for s in own.steps.iter_mut().chain(own.hints.iter_mut()) {
        *s = polish_quotes(source, s);
        // "1. Przeczytaj..." in a list the page numbers itself.
        if let Some((n, rest)) = s.split_once(['.', ')'])
            && !n.is_empty()
            && n.chars().all(|c| c.is_ascii_digit())
            && rest.starts_with(' ')
        {
            *s = rest.trim().to_string();
        }
    }
    own
}

/// One task of a version against the class's: its data is still there, nothing gives the answer
/// away. The reason is in Polish, for the next attempt's prompt.
pub fn check_task(source: &Value, own: &OwnTask) -> Result<(), String> {
    let mut v = json!(own);
    if let Some(s) = stray(&v) {
        return Err(format!("w tekście jest fragment JSON: {s}"));
    }
    if own.instruction.chars().count() > TEXT_CHARS || own.steps.len() + own.hints.len() > 20 {
        return Err("zadanie jest za długie".into());
    }
    v["answer"] = source["answer"].clone();
    task_kept(source, &v)?;
    answer_hidden(source, &v)?;
    key_hidden(source, own)?;
    if source["kind"] == "calc" {
        let now = numbers(&format!("{}\n{}", own.instruction, own.steps.join("\n")));
        let was = numbers(source["instruction"].as_str().unwrap_or_default());
        if let Some(n) = was.difference(&now).next() {
            return Err(format!(
                "w zadaniu brakuje liczby {n} - zostaw wszystkie dane"
            ));
        }
    }
    Ok(())
}

/// A whole answer: every asked task once and nothing else, each with its data, and not simply the
/// class's tasks sent back.
pub fn check_all(source: &Value, own: &[OwnTask]) -> Result<(), String> {
    let asked = source["tasks"].as_array().map_or(&[][..], Vec::as_slice);
    let want: Vec<u64> = asked.iter().filter_map(|t| t["n"].as_u64()).collect();
    let got: Vec<u64> = own.iter().map(|o| o.n.into()).collect();
    if want != got {
        return Err(format!(
            "mają być zadania o numerach {want:?}, a są {got:?}"
        ));
    }
    for (t, o) in asked.iter().zip(own) {
        check_task(t, o).map_err(|e| format!("zadanie {}: {e}", o.n))?;
    }
    let same = asked.iter().zip(own).all(|(t, o)| {
        t["instruction"] == json!(o.instruction)
            && t["steps"] == json!(o.steps)
            && t["hints"] == json!(o.hints)
    });
    if same {
        return Err("zadania są takie same jak dla klasy".into());
    }
    Ok(())
}

/// A group's tasks in a chat prompt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackGroup {
    /// "A", "B".
    pub name: String,
    /// As `source`.
    pub source: Value,
}

/// A pupil of a chat prompt with the group whose tasks they get.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackTaker {
    /// The version's code and what helps the pupil.
    #[serde(flatten)]
    pub who: PackPupil,
    /// The group.
    pub group: String,
}

/// Several pupils' versions of one homework in one prompt for the teacher's own chat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TasksPack {
    /// Subject, class and the homework's title as the topic.
    pub lesson: VersionLesson,
    /// The groups some of the pupils have.
    pub groups: Vec<PackGroup>,
    /// The pupils.
    pub pupils: Vec<PackTaker>,
}

/// What the prompt says of the profile: the clock's and the page's needs are not the text's.
pub fn for_text(p: &VersionNeeds) -> VersionNeeds {
    let mut p = p.clone();
    p.needs
        .retain(|n| !["more_time", "fewer_tasks", "large_print"].contains(&n.as_str()));
    p
}

#[cfg(test)]
#[path = "task_version_tests.rs"]
mod tests;

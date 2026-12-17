//! Phase 23 Stage 2, step H3: a homework's tasks as the pupil sees them and the teacher's key,
//! built from a ready pack's karta pracy, kartkówka or sprawdzian (or from a loaded exam,
//! `exam.rs`), and the automatic check of what can be checked without the teacher: choice
//! questions with a known right option, and calculations whose key is a plain number.

use crate::studio::{GradeStep, Quiz, QuizVariant, Test, Worksheet};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Kinds of a task: a worked example (read only), an open answer, a choice, a calculation.
pub const TASK_KINDS: [&str; 4] = ["example", "open", "choice", "calc"];

/// Most tasks in one variant.
pub const MAX_TASKS: usize = 60;

/// One task as the pupil sees it (no answer).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    /// Number in the variant, from 1.
    pub n: u16,
    /// One of `TASK_KINDS`.
    pub kind: String,
    /// The task.
    pub text: String,
    /// Options of a choice task.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
    /// Points (0: not given).
    #[serde(default)]
    pub points: u16,
    /// Steps of a worked example or a guided task.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<String>,
    /// Hints (behind "Podpowiedź").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hints: Vec<String>,
}

/// The teacher's key of one task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyItem {
    /// The task's number.
    pub n: u16,
    /// The answer as written in the key.
    #[serde(default)]
    pub answer: String,
    /// The right option of a choice task (from 0), when known - then it is checked automatically.
    #[serde(default)]
    pub correct: Option<usize>,
}

/// A group's tasks ("A", "B"; a karta pracy or an exam has one, "A").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Variant {
    /// "A", "B"...
    pub name: String,
    /// Tasks.
    pub tasks: Vec<Task>,
}

/// A group's key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyVariant {
    /// The group's name.
    pub name: String,
    /// One per task.
    pub items: Vec<KeyItem>,
}

/// A homework's content before the teacher sets its window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Built {
    /// Title.
    pub title: String,
    /// Instructions above the tasks.
    #[serde(default)]
    pub intro: String,
    /// Groups.
    pub variants: Vec<Variant>,
    /// The key, group by group.
    pub key: Vec<KeyVariant>,
    /// A sprawdzian's grading scale (highest grade first).
    #[serde(default)]
    pub scale: Vec<GradeStep>,
    /// Minutes the pack plans for it (a kartkówka, a sprawdzian).
    #[serde(default)]
    pub minutes: Option<u16>,
}

/// What pupils see of a homework, as stored (`homework.content`): no answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Content {
    /// Instructions above the tasks.
    #[serde(default)]
    pub intro: String,
    /// Groups.
    pub variants: Vec<Variant>,
    /// A sprawdzian's grading scale.
    #[serde(default)]
    pub scale: Vec<GradeStep>,
}

impl Built {
    /// The pupils' part.
    pub fn content(&self) -> Content {
        Content {
            intro: self.intro.clone(),
            variants: self.variants.clone(),
            scale: self.scale.clone(),
        }
    }
}

/// The right option of a choice task from its key: "b) ..." or "B" by letter, otherwise the one
/// option whose text the key contains (the longest, when one option's text is inside another's).
pub fn correct_option(options: &[String], answer: &str) -> Option<usize> {
    let a = answer.trim().to_lowercase();
    let mut chars = a.chars();
    let first = chars.next()?;
    let rest: String = chars.collect();
    let rest = rest.trim();
    let lettered =
        rest.is_empty() || rest == "." || rest.starts_with(')') || rest.starts_with(". ");
    if first.is_ascii_lowercase() && lettered {
        let i = (first as u8 - b'a') as usize;
        if i < options.len() {
            return Some(i);
        }
    }
    let matches: Vec<(usize, usize)> = options
        .iter()
        .enumerate()
        .map(|(i, o)| (i, o.trim().to_lowercase()))
        .filter(|(_, o)| !o.is_empty() && a.contains(o.as_str()))
        .map(|(i, o)| (i, o.chars().count()))
        .collect();
    let longest = matches.iter().map(|m| m.1).max()?;
    let best: Vec<usize> = matches
        .iter()
        .filter(|m| m.1 == longest)
        .map(|m| m.0)
        .collect();
    (best.len() == 1).then(|| best[0])
}

/// From a karta pracy: every task, or only part C ("rozszerzenie lub praca domowa"). Worked
/// examples stay as examples to read.
pub fn from_worksheet(w: &Worksheet, part_c_only: bool) -> Built {
    let picked = w
        .tasks
        .iter()
        .filter(|t| !part_c_only || t.part.trim().eq_ignore_ascii_case("c"));
    let (mut tasks, mut items) = (Vec::new(), Vec::new());
    for (i, t) in picked.enumerate() {
        let n = i as u16 + 1;
        let example = t.kind == "worked";
        tasks.push(Task {
            n,
            kind: if example { "example" } else { "open" }.into(),
            text: t.instruction.clone(),
            options: Vec::new(),
            points: if example { 0 } else { t.points.into() },
            steps: t.steps.clone(),
            hints: t.hints.clone(),
        });
        items.push(KeyItem {
            n,
            answer: t.answer.clone(),
            correct: None,
        });
    }
    Built {
        title: w.title.clone(),
        intro: String::new(),
        variants: vec![Variant {
            name: "A".into(),
            tasks,
        }],
        key: vec![KeyVariant {
            name: "A".into(),
            items,
        }],
        scale: Vec::new(),
        minutes: None,
    }
}

fn from_variants(
    title: &str,
    variants: &[QuizVariant],
    minutes: u16,
    scale: &[GradeStep],
) -> Built {
    let (mut vs, mut ks) = (Vec::new(), Vec::new());
    for v in variants {
        let (mut tasks, mut items) = (Vec::new(), Vec::new());
        for (i, q) in v.questions.iter().enumerate() {
            let n = i as u16 + 1;
            let kind = if TASK_KINDS[1..].contains(&q.kind.as_str()) {
                q.kind.as_str()
            } else {
                "open"
            };
            let options = if kind == "choice" {
                q.options.clone()
            } else {
                Vec::new()
            };
            items.push(KeyItem {
                n,
                answer: q.answer.clone(),
                correct: (kind == "choice")
                    .then(|| correct_option(&options, &q.answer))
                    .flatten(),
            });
            tasks.push(Task {
                n,
                kind: kind.into(),
                text: q.text.clone(),
                options,
                points: q.points.into(),
                steps: Vec::new(),
                hints: Vec::new(),
            });
        }
        let name = if v.name.trim().is_empty() {
            "A".to_string()
        } else {
            v.name.trim().to_string()
        };
        vs.push(Variant {
            name: name.clone(),
            tasks,
        });
        ks.push(KeyVariant { name, items });
    }
    Built {
        title: title.to_string(),
        intro: String::new(),
        variants: vs,
        key: ks,
        scale: scale.to_vec(),
        minutes: (minutes > 0).then_some(minutes),
    }
}

/// From a kartkówka: its groups A and B.
pub fn from_quiz(q: &Quiz) -> Built {
    from_variants(&q.title, &q.variants, q.minutes, &[])
}

/// From a sprawdzian: its groups and its grading scale.
pub fn from_test(t: &Test) -> Built {
    from_variants(&t.title, &t.variants, t.minutes, &t.scale)
}

/// The group of a register number, as on paper: odd numbers A, even numbers B.
pub fn variant_for(number: i16, variants: usize) -> usize {
    if variants < 2 {
        0
    } else {
        ((number.max(1) - 1) % 2) as usize
    }
}

/// What the teacher may save: a title, 1-60 tasks per group of known kinds, a choice with at
/// least two options, a key for every task and only for them. The error code otherwise.
pub fn validate(b: &Built) -> Result<(), &'static str> {
    let title = b.title.trim().chars().count();
    if title == 0 || title > 200 || b.intro.chars().count() > 4000 {
        return Err("invalid_homework");
    }
    if b.variants.is_empty() || b.variants.len() > 4 || b.key.len() != b.variants.len() {
        return Err("invalid_homework");
    }
    for (v, k) in b.variants.iter().zip(&b.key) {
        if v.name != k.name || v.tasks.is_empty() || v.tasks.len() > MAX_TASKS {
            return Err(if v.tasks.is_empty() {
                "homework_empty"
            } else {
                "invalid_homework"
            });
        }
        for (i, t) in v.tasks.iter().enumerate() {
            let text = t.text.trim().chars().count();
            let bad = t.n as usize != i + 1
                || !TASK_KINDS.contains(&t.kind.as_str())
                || text == 0
                || text > 4000
                || t.points > 100
                || t.options.len() > 10
                || t.options
                    .iter()
                    .any(|o| o.trim().is_empty() || o.chars().count() > 500)
                || (t.kind == "choice" && t.options.len() < 2)
                || t.steps.len() + t.hints.len() > 20;
            if bad {
                return Err("invalid_homework");
            }
        }
        let numbers: Vec<u16> = k.items.iter().map(|i| i.n).collect();
        let expected: Vec<u16> = v.tasks.iter().map(|t| t.n).collect();
        let bad_key = numbers != expected
            || k.items.iter().zip(&v.tasks).any(|(i, t)| {
                i.answer.chars().count() > 4000 || i.correct.is_some_and(|c| c >= t.options.len())
            });
        if bad_key {
            return Err("invalid_homework");
        }
    }
    Ok(())
}

/// A number as written in a key or by a pupil ("12,5", " -3 "), or `None`.
pub(crate) fn number(s: &str) -> Option<f64> {
    let t = s.trim().replace(',', ".").replace(['\u{a0}', ' '], "");
    if t.is_empty()
        || !t
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | '-'))
    {
        return None;
    }
    t.parse().ok()
}

/// One task's automatic result: right, wrong, or `None` - for the teacher.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Checked {
    /// Task.
    pub n: u16,
    /// Right or wrong; `None` - not checked automatically.
    pub right: Option<bool>,
    /// Points given automatically.
    pub points: u16,
}

/// The automatic check of a pupil's answers (`{"1": "text", "2": 1}` - an option's index for a
/// choice): points for right choices and plain-number calculations; the rest waits for the teacher.
pub fn check(tasks: &[Task], key: &[KeyItem], answers: &Map<String, Value>) -> Vec<Checked> {
    tasks
        .iter()
        .filter(|t| t.kind != "example")
        .map(|t| {
            let k = key.iter().find(|k| k.n == t.n);
            let given = answers.get(&t.n.to_string());
            let right = match (t.kind.as_str(), k) {
                (
                    "choice",
                    Some(KeyItem {
                        correct: Some(c), ..
                    }),
                ) => Some(
                    given
                        .and_then(Value::as_u64)
                        .is_some_and(|g| g as usize == *c),
                ),
                ("calc", Some(k)) => number(&k.answer).map(|want| {
                    given
                        .and_then(Value::as_str)
                        .and_then(number)
                        .is_some_and(|got| (got - want).abs() <= 1e-9 * want.abs().max(1.0))
                }),
                _ => None,
            };
            Checked {
                n: t.n,
                right,
                points: if right == Some(true) { t.points } else { 0 },
            }
        })
        .collect()
}

/// The highest points of a group (examples count nothing).
pub fn max_points(tasks: &[Task]) -> u32 {
    tasks
        .iter()
        .filter(|t| t.kind != "example")
        .map(|t| u32::from(t.points))
        .sum()
}

/// A grade from the scale for `points` of `max` (the scale's highest grade first), when the
/// scale and the points allow it.
pub fn grade_for(scale: &[GradeStep], points: u32, max: u32) -> Option<String> {
    if max == 0 || scale.is_empty() {
        return None;
    }
    let percent = points * 100 / max;
    scale
        .iter()
        .find(|s| percent >= u32::from(s.from_percent))
        .map(|s| s.grade.clone())
}

#[cfg(test)]
#[path = "task_tests.rs"]
mod tests;

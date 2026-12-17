//! Phase 23 Stage 2, step H3 ("Wczytaj egzamin"): an exam the teacher pastes or loads (a .docx or
//! .pdf, its text extracted as in the studio) split into numbered tasks - with choice options,
//! points and, when the text has one, the answer key after "Klucz" / "Odpowiedzi". No AI, so it
//! works the same in every assistant mode; the teacher checks the result before giving it.
//!
//! What it recognises: "Zadanie 3." / "Zad. 3" / "3." / "3)" starting a task (a bare number only
//! as the next one, so a numbered list inside a task stays in it); options "A." "B)" in order, or
//! "a)" "b)" when the task asks to choose ("Wybierz", "Zaznacz", "Podkreśl"...); points "(2 pkt)",
//! "[0-3 p.]"; key lines "3. B", "Zad. 3 - Słowacki", or "1B 2C 3A" in one line. A key that is a
//! plain number makes the task a calculation, checked automatically.

use super::task::{Built, KeyItem, KeyVariant, MAX_TASKS, Task, Variant, correct_option, number};
use regex::Regex;
use std::sync::LazyLock;

fn re(p: &str) -> Regex {
    Regex::new(p).expect("valid pattern")
}

static TASK: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)^\s*(?:zadanie|zad\.)\s*(\d{1,2})\s*[.):]?\s*(.*)$"));
static NUMBERED: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*(\d{1,2})\s*[.)]\s+(\S.*)$"));
static UPPER: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*([A-H])\s*[.)]\s+(\S.*)$"));
static LOWER: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*([a-h])\s*\)\s+(\S.*)$"));
static CUE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)(wybierz|zaznacz|podkreśl|wskaż|otocz|prawidłow|poprawn)"));
static POINTS: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)\s*[(\[]\s*(?:\d{1,2}\s*[-–]\s*)?(\d{1,2})\s*(?:pkt\.?|p\.|punkt\w*)\s*[)\]]")
});
static KEY_HEAD: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)^\s*(?:klucz(?:\s+odpowiedzi)?|odpowiedzi|rozwiązania|model\s+odpowiedzi)\s*:?\s*$")
});
static KEY_LINE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)^\s*(?:zad(?:anie|\.)?\s*)?(\d{1,2})\s*[.):\-–]\s*(.+)$"));
static KEY_PAIR: LazyLock<Regex> = LazyLock::new(|| re(r"(\d{1,2})\s*[.):\-–]?\s*([A-H])\b"));

/// A task as read, before it is numbered again.
#[derive(Default)]
struct Draft {
    /// The number in the text.
    num: u16,
    /// Lines of the task; `true` - a lettered line "a) ..." that may be an option.
    lines: Vec<(String, bool)>,
    /// Options "A." "B." in order.
    options: Vec<String>,
}

impl Draft {
    fn push(&mut self, l: &str) {
        let expected = |n: usize| (b'A' + n as u8) as char;
        if let Some(c) = UPPER.captures(l)
            && c[1].starts_with(expected(self.options.len()))
        {
            self.options.push(c[2].trim().to_string());
            return;
        }
        let lettered = self.lines.iter().filter(|(_, o)| *o).count();
        let lower = LOWER
            .captures(l)
            .is_some_and(|c| c[1].starts_with(expected(lettered).to_ascii_lowercase()));
        self.lines.push((l.trim().to_string(), lower));
    }

    fn task(self, n: u16) -> (Task, u16) {
        let mut text: Vec<String> = Vec::new();
        let mut lettered: Vec<String> = Vec::new();
        for (l, o) in &self.lines {
            if *o {
                lettered.push(l.clone());
            } else {
                text.push(l.clone());
            }
        }
        let mut options = self.options;
        if options.len() < 2 && lettered.len() >= 2 && CUE.is_match(&text.join(" ")) {
            options = lettered
                .iter()
                .filter_map(|l| LOWER.captures(l).map(|c| c[2].trim().to_string()))
                .collect();
        } else {
            // Not options after all: the lines stay in the task, where they were.
            text = self.lines.iter().map(|(l, _)| l.clone()).collect();
            if options.len() < 2 {
                text.extend(
                    options
                        .drain(..)
                        .enumerate()
                        .map(|(i, o)| format!("{}. {o}", (b'A' + i as u8) as char)),
                );
            }
        }
        let mut joined = text.join("\n");
        let points = POINTS
            .captures(&joined)
            .and_then(|c| c[1].parse().ok())
            .unwrap_or(0);
        joined = POINTS.replace(&joined, "").trim().to_string();
        let kind = if options.len() >= 2 { "choice" } else { "open" };
        let task = Task {
            n,
            kind: kind.into(),
            text: joined,
            options,
            points,
            steps: Vec::new(),
            hints: Vec::new(),
        };
        (task, self.num)
    }
}

/// The key's answers by the task numbers of the text.
fn key_answers(lines: &[&str]) -> Vec<(u16, String)> {
    let mut out: Vec<(u16, String)> = Vec::new();
    for l in lines.iter().map(|l| l.trim()).filter(|l| !l.is_empty()) {
        let pairs: Vec<(u16, String)> = KEY_PAIR
            .captures_iter(l)
            .filter_map(|c| Some((c[1].parse().ok()?, c[2].to_string())))
            .collect();
        if pairs.len() >= 2 {
            out.extend(pairs);
        } else if let Some(c) = KEY_LINE.captures(l)
            && let Ok(n) = c[1].parse()
        {
            out.push((n, c[2].trim().to_string()));
        } else if let Some(last) = out.last_mut() {
            last.1 = format!("{}\n{l}", last.1);
        }
    }
    out
}

/// Split an exam's text into a homework's tasks and key (one group, "A"). The title is the first
/// line before the tasks, the rest of those lines the instructions.
pub fn parse(text: &str) -> Built {
    let (mut title, mut intro) = (String::new(), Vec::new());
    let mut drafts: Vec<Draft> = Vec::new();
    let mut key_lines: Vec<&str> = Vec::new();
    let mut in_key = false;
    for l in text.lines().take(5000) {
        if in_key {
            key_lines.push(l);
            continue;
        }
        if KEY_HEAD.is_match(l) {
            in_key = true;
            continue;
        }
        let next = drafts.last().map_or(1, |d| d.num + 1);
        let start = TASK.captures(l).or_else(|| {
            NUMBERED
                .captures(l)
                .filter(|c| c[1].parse::<u16>() == Ok(next))
        });
        if let Some(c) = start {
            let mut d = Draft {
                num: c[1].parse().unwrap_or(next),
                ..Draft::default()
            };
            if !c[2].trim().is_empty() {
                d.push(&c[2]);
            }
            drafts.push(d);
        } else if let Some(d) = drafts.last_mut() {
            if !l.trim().is_empty() {
                d.push(l);
            }
        } else if !l.trim().is_empty() {
            if title.is_empty() {
                title = l.trim().to_string();
            } else {
                intro.push(l.trim().to_string());
            }
        }
    }
    let mut tasks = Vec::new();
    let mut nums = Vec::new();
    for (i, d) in drafts.into_iter().take(MAX_TASKS).enumerate() {
        let (t, num) = d.task(i as u16 + 1);
        tasks.push(t);
        nums.push(num);
    }
    let answers = key_answers(&key_lines);
    let items = tasks
        .iter_mut()
        .zip(&nums)
        .map(|(t, num)| {
            let answer = answers
                .iter()
                .find(|(n, _)| n == num)
                .map(|(_, a)| a.clone())
                .unwrap_or_default();
            if t.kind == "open" && number(&answer).is_some() {
                t.kind = "calc".into();
            }
            let correct = (t.kind == "choice")
                .then(|| correct_option(&t.options, &answer))
                .flatten();
            KeyItem {
                n: t.n,
                answer,
                correct,
            }
        })
        .collect();
    Built {
        title,
        intro: intro.join("\n"),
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

#[cfg(test)]
#[path = "exam_tests.rs"]
mod tests;

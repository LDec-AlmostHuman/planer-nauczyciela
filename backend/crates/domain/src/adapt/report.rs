//! Step A4 (the user, 2026-12-12): a pupil's report and its summary "jak się uczy" - 3-5 sentences
//! for the teacher from what Planer recorded, with suggested changes to the profile the teacher
//! accepts or not. The assistant gets lessons, times, checks and points - never a register number
//! or a name - and may not write a diagnosis or a number it was not given.

use super::profile::NEEDS;
use super::version::VersionNeeds;
use crate::generation::Usage;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// The latest lessons the assistant is told about (a local model's context is 8k tokens).
pub const MAX_LESSONS: usize = 15;
/// The latest works.
pub const MAX_WORKS: usize = 12;
/// Suggestions in one summary.
pub const MAX_SUGGESTIONS: usize = 3;
/// Longest summary (characters): five long sentences.
const SUMMARY_MAX: usize = 1_200;

/// A part of a lesson the pupil had on screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportPart {
    /// Kind of material, or "check".
    pub part: String,
    /// Time on it, all days together.
    pub seconds: u32,
    /// Times opened.
    pub opens: u32,
}

/// "Sprawdź, co potrafisz" of a lesson.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportCheck {
    /// Answers given until the right one.
    pub tries: u16,
    /// The first was right; `None` - not answered.
    pub first_right: Option<bool>,
    /// The right answer came in the end.
    pub right: bool,
    /// Ticked in "Czy potrafię...?".
    pub ticked: u16,
    /// Items of that list.
    pub items: u16,
}

/// What the pupil did in one lesson.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportLesson {
    /// Topic.
    pub topic: String,
    /// The last day the pupil was there.
    pub day: NaiveDate,
    /// The parts, in the lesson's order.
    pub parts: Vec<ReportPart>,
    /// "Sprawdź, co potrafisz", when used.
    pub check: Option<ReportCheck>,
    /// The pupil has a version of their own.
    pub own: bool,
}

/// A homework or a test of the class and how this pupil did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportWork {
    /// Title.
    pub title: String,
    /// todo | missed | started | submitted | returned
    pub state: String,
    /// Points, once every task is checked (by the teacher, or all automatically).
    pub points: Option<u32>,
    /// Points of the group's tasks.
    pub max: u32,
    /// The mark, once given.
    pub mark: Option<String>,
    /// The teacher's descriptive grade, once returned.
    pub feedback: Option<String>,
}

/// Gateway task: the summary of one pupil.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportTask {
    /// Subject, e.g. "Język polski".
    pub subject: String,
    /// School type and grade.
    pub class: String,
    /// The profile now: zalecenia, note, the pupil's own choices.
    pub pupil: VersionNeeds,
    /// Lessons, oldest first.
    pub lessons: Vec<ReportLesson>,
    /// Works, oldest first.
    pub works: Vec<ReportWork>,
}

/// A change to the profile for the teacher to accept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Suggestion {
    /// Zalecenie (its code).
    pub need: String,
    /// add | remove
    pub change: String,
    /// Why, in one sentence.
    pub reason: String,
}

/// The assistant's summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportDraft {
    /// 3-5 sentences for the teacher.
    pub summary: String,
    /// Suggested changes.
    #[serde(default)]
    pub suggestions: Vec<Suggestion>,
}

/// The gateway's answer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportResult {
    /// The summary.
    pub draft: ReportDraft,
    /// Token usage.
    pub usage: Usage,
}

/// Enough recorded for a suggestion: one lesson is not a habit, two or a checked work may be.
/// (2026-12-12: from one minute with one note Bielik suggested three changes.)
pub fn may_suggest(t: &ReportTask) -> bool {
    t.lessons.len() >= 2 || t.works.iter().any(|w| w.points.is_some())
}

/// Enough recorded to say anything: five minutes in the lessons, or a work handed in.
pub fn enough(lessons: &[ReportLesson], works: &[ReportWork]) -> bool {
    let seconds: u32 = lessons
        .iter()
        .flat_map(|l| &l.parts)
        .map(|p| p.seconds)
        .sum();
    seconds >= 5 * 60 || works.iter().any(|w| w.points.is_some())
}

/// Words of an orzeczenie or a diagnosis; the summary says what the pupil does, not what they have.
const DIAGNOSES: [&str; 11] = [
    "dysleks",
    "dysgraf",
    "dyskalkul",
    "dysortograf",
    "adhd",
    "autyz",
    "asperger",
    "zaburzen",
    "niepełnosprawn",
    "orzeczeni",
    "diagnoz",
];

fn sentences(s: &str) -> usize {
    let mut it = s.trim().chars().peekable();
    let mut n = 0;
    while let Some(c) = it.next() {
        if matches!(c, '.' | '!' | '?' | '…') && it.peek().is_none_or(|x| x.is_whitespace()) {
            n += 1;
        }
    }
    n
}

/// Every number of a text ("9/10" gives 9 and 10).
fn numbers(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !c.is_ascii_digit())
        .filter(|n| !n.is_empty())
}

/// The summary as it may be shown: 2-8 sentences, no diagnosis, only numbers that stand in
/// `facts` (the prompt); and the suggestions that make sense for this profile - a known need, added
/// when not ticked or removed when ticked, once, with a reason. The error is for the next attempt.
pub fn fit(draft: ReportDraft, needs: &[String], facts: &str) -> Result<ReportDraft, String> {
    let summary = draft
        .summary
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let n = sentences(&summary);
    if !(2..=8).contains(&n) || summary.chars().count() > SUMMARY_MAX {
        return Err(format!("podsumowanie ma mieć od 3 do 5 zdań, a ma {n}"));
    }
    let known: std::collections::HashSet<&str> = numbers(facts).collect();
    let bad = |text: &str| -> Option<String> {
        let low = text.to_lowercase();
        if let Some(w) = DIAGNOSES.iter().find(|w| low.contains(*w)) {
            return Some(format!("nie pisz o diagnozie ani orzeczeniu („{w}...”)"));
        }
        numbers(text)
            .find(|n| !known.contains(n))
            .map(|n| format!("liczby {n} nie ma w danych - używaj tylko liczb, które tam są"))
    };
    if let Some(e) = bad(&summary) {
        return Err(e);
    }
    let mut suggestions: Vec<Suggestion> = Vec::new();
    for s in draft.suggestions {
        let ticked = needs.contains(&s.need);
        let fits = match s.change.as_str() {
            "add" => !ticked,
            "remove" => ticked,
            _ => false,
        };
        let known_need = NEEDS.iter().any(|n| n.code == s.need);
        let once = suggestions.iter().all(|x| x.need != s.need);
        let reason = s.reason.trim();
        if known_need && fits && once && !reason.is_empty() && bad(reason).is_none() {
            suggestions.push(Suggestion {
                reason: reason.to_string(),
                ..s
            });
        }
    }
    suggestions.truncate(MAX_SUGGESTIONS);
    Ok(ReportDraft {
        summary,
        suggestions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FACTS: &str = "Karta pracy: 12 min; 2 z 3 pytań; 9/10 pkt";

    fn draft(summary: &str, suggestions: &[(&str, &str, &str)]) -> ReportDraft {
        ReportDraft {
            summary: summary.into(),
            suggestions: suggestions
                .iter()
                .map(|(need, change, reason)| Suggestion {
                    need: need.to_string(),
                    change: change.to_string(),
                    reason: reason.to_string(),
                })
                .collect(),
        }
    }

    #[test]
    fn test_a_summary_keeps_to_the_facts() {
        let ok = "Uczeń najdłużej pracuje z kartą pracy (12 min).  Na 2 z 3 pytań odpowiada od razu.\nW sprawdzianie ma 9/10 pkt.";
        let got = fit(draft(ok, &[]), &[], FACTS).unwrap();
        assert!(got.summary.contains("12 min). Na 2"), "one paragraph");
        for (bad, why) in [
            ("Krótko.", "1"),
            ("Uczeń pracuje 45 minut. To dużo.", "45"),
            ("Uczeń ma cechy dysleksji. Pracuje 12 min.", "diagnozie"),
        ] {
            let e = fit(draft(bad, &[]), &[], FACTS).unwrap_err();
            assert!(e.contains(why), "{bad}: {e}");
        }
    }

    #[test]
    fn test_only_changes_that_fit_the_profile_are_suggested() {
        let text = "Uczeń wraca do przykładów. Notatkę czyta krótko.";
        let needs = ["shorter_texts".to_string()];
        let got = fit(
            draft(
                text,
                &[
                    ("shorter_texts", "add", "już zaznaczone"),
                    ("step_by_step", "add", "Wraca do kroków w karcie pracy."),
                    ("step_by_step", "add", "drugi raz"),
                    ("shorter_texts", "remove", "Czyta całą notatkę."),
                    ("wiecej_kawy", "add", "nie ma takiej"),
                    ("extended", "add", "Pracuje 99 minut."),
                    ("extended", "add", " "),
                ],
            ),
            &needs,
            FACTS,
        )
        .unwrap();
        let kept: Vec<(&str, &str)> = got
            .suggestions
            .iter()
            .map(|s| (s.need.as_str(), s.change.as_str()))
            .collect();
        assert_eq!(kept, [("step_by_step", "add"), ("shorter_texts", "remove")]);
    }

    #[test]
    fn test_nothing_is_said_about_nothing() {
        let lesson = |seconds| ReportLesson {
            topic: "T".into(),
            day: NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
            parts: vec![ReportPart {
                part: "note".into(),
                seconds,
                opens: 1,
            }],
            check: None,
            own: false,
        };
        let work = |points| ReportWork {
            title: "S".into(),
            state: "submitted".into(),
            points,
            max: 10,
            mark: None,
            feedback: None,
        };
        assert!(!enough(&[], &[]));
        assert!(!enough(&[lesson(120)], &[work(None)]));
        assert!(enough(&[lesson(200), lesson(100)], &[]));
        assert!(enough(&[], &[work(Some(0))]));
        let mut t = ReportTask {
            subject: "S".into(),
            class: "K".into(),
            pupil: VersionNeeds {
                needs: vec![],
                note: String::new(),
                choices: None,
            },
            lessons: vec![lesson(900)],
            works: vec![work(None)],
        };
        assert!(!may_suggest(&t), "one lesson is not a habit");
        t.lessons.push(lesson(60));
        assert!(may_suggest(&t));
    }
}

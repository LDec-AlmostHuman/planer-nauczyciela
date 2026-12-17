//! Phase 22 (the pilot teacher's prototype, its "Pakiet lekcji"): content shapes of the kinds
//! added to match it - the examples with a case study, the class-wide adapted version and the
//! review's check question on the exit ticket. Mirrored in the frontend `studio-full-pack-types.ts`.
//! The study note's paragraphs and the worksheet's parts, minutes and points are fields of the
//! older shapes (`materials_more::NoteSection`, `materials::WorksheetTask`).

use super::materials::WorksheetTask;
use super::materials_more::NoteSection;
use serde::{Deserialize, Serialize};

/// One worked example (the pilot teacher: "co najmniej 4 przykłady").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Example {
    /// Short title.
    pub title: String,
    /// The situation, with its data.
    pub situation: String,
    /// The analysis, step by step.
    pub analysis: String,
    /// What the example shows: the rule or the conclusion.
    pub shows: String,
}

/// One question of the case study, with the answer for the teacher's key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaseQuestion {
    /// The question.
    pub text: String,
    /// Expected answer (answer key).
    pub answer: String,
}

/// "Studium przypadku": a realistic, made-up situation with data and questions to analyse.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaseStudy {
    /// Title.
    pub title: String,
    /// The situation in a few paragraphs.
    pub description: String,
    /// Data: the first row holds the column names; empty when the description has it all.
    #[serde(default)]
    pub table: Vec<Vec<String>>,
    /// Questions.
    pub questions: Vec<CaseQuestion>,
}

/// "Przykłady i studium przypadku".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Examples {
    /// Title.
    pub title: String,
    /// The examples.
    pub examples: Vec<Example>,
    /// The case study.
    pub case_study: CaseStudy,
}

/// "Wersja dostosowana": the lesson's core in simpler words, for the whole class - the same
/// goals and the same minimum, no data about any pupil.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Adapted {
    /// Title.
    pub title: String,
    /// The study note in plain language (short sentences, hard words explained).
    pub sections: Vec<NoteSection>,
    /// How to work with the tasks, step by step.
    pub steps: Vec<String>,
    /// Simpler tasks that keep the core goals; their answers go to the answer key.
    pub tasks: Vec<WorksheetTask>,
}

/// The review's check question (the pilot teacher's "Powtórka": "Pytanie sprawdzające" with a hint and
/// feedback) - pupils answer it on their page in the pupils' module; printed with the key now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckQuestion {
    /// The question.
    pub text: String,
    /// Two to four options.
    pub options: Vec<String>,
    /// The correct option, as written in `options` (a letter "b" or "b)" also counts).
    pub answer: String,
    /// A hint before answering.
    pub hint: String,
    /// Why the correct option is right (shown after the answer).
    pub feedback: String,
}

impl CheckQuestion {
    /// Index of the correct option, if `answer` names one.
    pub fn correct(&self) -> Option<usize> {
        let norm = |s: &str| s.trim().trim_end_matches('.').to_lowercase();
        let a = norm(&self.answer);
        if let Some(i) = self.options.iter().position(|o| norm(o) == a) {
            return Some(i);
        }
        // "b", "b)" or "b) text": the letter of the option.
        let mut chars = a.chars();
        let letter = chars.next()?;
        let rest = chars.as_str();
        let i = (letter as usize).checked_sub('a' as usize)?;
        let named = rest.is_empty() || rest.starts_with(')') || rest.starts_with('.');
        (named && i < self.options.len()).then_some(i)
    }
}

/// Most examples and case-study rows a printed page holds.
const MAX_EXAMPLES: usize = 8;
const MAX_TABLE_ROWS: usize = 25;
const MAX_TABLE_COLUMNS: usize = 8;

/// The examples have one to eight examples and a case study with questions and a small table.
pub fn check_examples(e: &Examples) -> Result<(), String> {
    if e.examples.is_empty() || e.examples.len() > MAX_EXAMPLES {
        return Err("examples count".into());
    }
    let c = &e.case_study;
    if c.questions.is_empty() {
        return Err("case study without questions".into());
    }
    if c.table.len() > MAX_TABLE_ROWS || c.table.iter().any(|r| r.len() > MAX_TABLE_COLUMNS) {
        return Err("case study table".into());
    }
    Ok(())
}

/// The adapted version has some explanation and some tasks.
pub fn check_adapted(a: &Adapted) -> Result<(), String> {
    if a.sections.is_empty() || a.tasks.is_empty() {
        return Err("adapted version without explanation or tasks".into());
    }
    Ok(())
}

/// A check question names one of its two to four options.
pub fn check_question(q: &CheckQuestion) -> Result<(), String> {
    if !(2..=4).contains(&q.options.len()) || q.text.trim().is_empty() {
        return Err("check question options".into());
    }
    if q.correct().is_none() {
        // Phase 22 E3: what the model said, for the log (lesson content, no pupils' data).
        return Err(format!(
            "check question answer: {:?} is none of {:?}",
            q.answer, q.options
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(answer: &str) -> CheckQuestion {
        CheckQuestion {
            text: "Które zdanie jest prawdziwe?".into(),
            options: vec!["Pierwsze".into(), "Drugie".into(), "Trzecie".into()],
            answer: answer.into(),
            hint: String::new(),
            feedback: String::new(),
        }
    }

    #[test]
    fn test_check_question_answer_by_text_or_letter() {
        assert_eq!(q("drugie").correct(), Some(1));
        assert_eq!(q(" Trzecie. ").correct(), Some(2));
        assert_eq!(q("b").correct(), Some(1));
        assert_eq!(q("c) Trzecie").correct(), Some(2));
        assert_eq!(q("d)").correct(), None, "no fourth option");
        assert_eq!(q("Czwarte").correct(), None);
        assert!(check_question(&q("a")).is_ok());
        assert!(check_question(&q("inne")).is_err());
    }
}

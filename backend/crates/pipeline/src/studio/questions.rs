//! Phase 21 (the user: "loop of questions before the first prompt"): before the first proposal
//! the assistant asks up to three short questions about what the request leaves open - what the
//! pupils already know, how the scenario should look, what to stress. None when it says enough.

use super::{prompts, schemas};
use crate::{ATTEMPTS, PipelineError};
use domain::generation::Usage;
use domain::studio::{QuestionsResult, QuestionsTask};
use llm::{Hint, Provider, Request, Tier};

/// What to ask, after the class and the request.
const ASK: &str = "Zanim zaproponujesz lekcję, zadaj nauczycielowi najwyżej trzy krótkie pytania o to, czego \
brakuje w prośbie, a co naprawdę zmieni lekcję: co uczniowie już wiedzą o temacie, jak ma wyglądać scenariusz, \
na co położyć nacisk. Nie pytaj o to, co już jest podane wyżej (klasa, czas, etap, poziom trudności, metoda, \
uwagi i źródła nauczyciela). Każde pytanie to jedno zdanie po polsku, bez numeracji. Gdy prośba mówi \
wystarczająco dużo, zwróć pustą listę.";

/// Most questions the teacher is asked.
pub const MAX_QUESTIONS: usize = 3;

fn user(t: &QuestionsTask) -> String {
    format!(
        "{}\n{ASK}",
        prompts::brief(&t.context, &t.input, &t.sources)
    )
}

#[derive(serde::Deserialize)]
struct Raw {
    questions: Vec<String>,
}

/// Non-empty, distinct questions, at most three (cloud models are not held to the count).
pub fn tidy(raw: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for q in raw {
        let q = q.trim().to_string();
        if !q.is_empty() && !out.contains(&q) && out.len() < MAX_QUESTIONS {
            out.push(q);
        }
    }
    out
}

/// Run the questions task.
pub async fn run_questions(
    p: &Provider,
    task: &QuestionsTask,
) -> Result<QuestionsResult, PipelineError> {
    let req = Request {
        tier: Tier::Outline,
        system: prompts::SYSTEM.into(),
        user: user(task),
        schema: schemas::questions(),
        max_tokens: 600,
        hint: Hint::StudioQuestions {
            topic: task.input.topic.clone(),
            notes: task.input.notes.chars().count(),
        },
    };
    let mut usage = Usage::default();
    let mut last = String::new();
    for attempt in 1..=ATTEMPTS {
        let c = p.complete(&req).await?;
        usage.input_tokens += c.input_tokens;
        usage.output_tokens += c.output_tokens;
        match serde_json::from_str::<Raw>(&c.text) {
            Ok(r) => {
                return Ok(QuestionsResult {
                    questions: tidy(r.questions),
                    usage,
                });
            }
            Err(e) => last = e.to_string(),
        }
        tracing::warn!(attempt, error = %last, "studio questions rejected");
    }
    Err(PipelineError::Invalid(last))
}

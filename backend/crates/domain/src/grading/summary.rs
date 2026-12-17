//! Per-student summary: knowledge = weighted average of grade values over entries with a value
//! (missing data skipped and counted separately); participation listed, never averaged in.

use super::Scale;
use super::entry::{AssessmentInput, EntryInput, compute};
use serde::Serialize;
use uuid::Uuid;

/// An assessment with its entries.
pub struct Graded<'a> {
    /// Id.
    pub id: Uuid,
    /// Definition.
    pub input: &'a AssessmentInput,
    /// Entries.
    pub entries: &'a [EntryInput],
}

/// Knowledge result of a student.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Knowledge {
    /// Weighted average of grade values (2 decimals), `None` without graded entries.
    pub average: Option<f64>,
    /// Entries counted.
    pub graded: u32,
    /// Knowledge assessments without a value (not graded, absent, not applicable, no entry).
    pub missing: u32,
}

/// One participation observation.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Observation {
    /// Assessment.
    pub assessment_id: Uuid,
    /// Title.
    pub title: String,
    /// State (missing = `not_graded`).
    pub state: String,
    /// Level description or grade label.
    pub result: Option<String>,
}

/// Summary of one student.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StudentSummary {
    /// Student.
    pub id: Uuid,
    /// Name.
    pub name: String,
    /// Knowledge.
    pub knowledge: Knowledge,
    /// Participation observations.
    pub participation: Vec<Observation>,
}

/// Build the summary of one student.
pub fn student(
    id: Uuid,
    name: &str,
    assessments: &[Graded],
    scale: Option<&Scale>,
) -> StudentSummary {
    let (mut sum, mut weights, mut graded, mut missing) = (0.0, 0.0, 0u32, 0u32);
    let mut participation = Vec::new();
    for a in assessments {
        let entry = a.entries.iter().find(|e| e.student_id == id);
        let computed = entry.map(|e| compute(a.input, e, scale));
        if a.input.area == "participation" {
            participation.push(Observation {
                assessment_id: a.id,
                title: a.input.title.clone(),
                state: entry.map_or_else(|| "not_graded".to_string(), |e| e.state.clone()),
                result: computed.and_then(|c| c.result),
            });
            continue;
        }
        match computed.and_then(|c| c.value) {
            Some(v) => {
                let w = f64::from(a.input.weight);
                sum += v * w;
                weights += w;
                graded += 1;
            }
            None => missing += 1,
        }
    }
    let average = (weights > 0.0).then(|| (sum / weights * 100.0).round() / 100.0);
    StudentSummary {
        id,
        name: name.to_string(),
        knowledge: Knowledge {
            average,
            graded,
            missing,
        },
        participation,
    }
}

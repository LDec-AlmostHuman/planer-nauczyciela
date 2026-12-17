//! Summary of a student round (Phase 11, COMPLIANCE-REVIEW: CR-04): the teacher's view with
//! every answer, and the anonymous summary sent to the generator (hidden answers left out).

use super::rounds::PREFERENCES;
use chrono::Utc;
use db::studio::rounds::{Response, Round};
use domain::studio::{Count, PreferenceCount, StudentInput};
use serde::Serialize;
use uuid::Uuid;

/// One student question in the teacher's summary.
#[derive(Serialize)]
pub struct QuestionItem {
    id: Uuid,
    text: String,
    hidden: bool,
}

/// Summary for the teacher.
#[derive(Serialize)]
pub struct Summary {
    questions: Vec<QuestionItem>,
    options: Vec<Count>,
    preferences: Vec<PreferenceCount>,
}

/// Round as shown to the teacher.
#[derive(Serialize)]
pub struct RoundView {
    #[serde(flatten)]
    round: Round,
    path: String,
    closed: bool,
    responses: usize,
    summary: Summary,
}

fn counts(r: &Round, resp: &[&Response]) -> (Vec<Count>, Vec<PreferenceCount>) {
    let options = r
        .options
        .iter()
        .enumerate()
        .map(|(i, label)| Count {
            label: label.clone(),
            count: resp
                .iter()
                .filter(|x| x.choices.contains(&(i as u32)))
                .count() as u32,
        })
        .collect();
    let preferences = PREFERENCES
        .iter()
        .map(|p| PreferenceCount {
            code: (*p).to_string(),
            count: resp
                .iter()
                .filter(|x| x.preferences.iter().any(|y| y == p))
                .count() as u32,
        })
        .filter(|c| c.count > 0)
        .collect();
    (options, preferences)
}

/// Teacher's view of a round with its answers.
pub fn view(r: Round, resp: &[Response]) -> RoundView {
    let visible: Vec<&Response> = resp.iter().filter(|x| !x.hidden).collect();
    let (options, preferences) = counts(&r, &visible);
    let questions = resp
        .iter()
        .filter_map(|x| {
            x.question.clone().map(|text| QuestionItem {
                id: x.id,
                text,
                hidden: x.hidden,
            })
        })
        .collect();
    RoundView {
        path: format!("/u/{}", r.token),
        closed: r.closed(Utc::now()),
        responses: resp.len(),
        summary: Summary {
            questions,
            options,
            preferences,
        },
        round: r,
    }
}

/// Anonymous summary sent to the generator (hidden answers left out).
pub fn student_input(r: &Round, resp: &[Response]) -> StudentInput {
    let visible: Vec<&Response> = resp.iter().filter(|x| !x.hidden).collect();
    let (options, preferences) = counts(r, &visible);
    StudentInput {
        responses: visible.len() as u32,
        questions: visible.iter().filter_map(|x| x.question.clone()).collect(),
        options,
        preferences,
    }
}

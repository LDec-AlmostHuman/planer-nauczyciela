//! Class grade summary and CSV export (Phase 12, COMPLIANCE-REVIEW: CR-02). Knowledge averages
//! skip missing data; participation is listed separately.

use crate::auth::CurrentUser;
use crate::error::ApiResult;
use crate::routes::assessments::guard;
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use db::grading::Assessment;
use domain::grading::entry::EntryInput;
use domain::grading::summary::{Graded, StudentSummary, student};
use serde::Serialize;
use uuid::Uuid;

/// Summary of a class.
#[derive(Serialize)]
pub struct Grades {
    students: Vec<StudentSummary>,
    assessments: Vec<Assessment>,
}

async fn build(state: &AppState, cu: &CurrentUser, id: Uuid) -> ApiResult<Grades> {
    let school_id = guard(state, cu, id).await?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let scale = db::grading::scale(&mut tx, school_id).await?;
    let students = db::roster::list(&mut tx, id).await?;
    let assessments = db::grading::list(&mut tx, id).await?;
    let mut entries: Vec<Vec<EntryInput>> = Vec::new();
    for a in &assessments {
        entries.push(db::grading_entries::list(&mut tx, a.id).await?);
    }
    tx.commit().await?;
    let graded: Vec<Graded> = assessments
        .iter()
        .zip(&entries)
        .map(|(a, e)| Graded {
            id: a.id,
            input: &a.input,
            entries: e,
        })
        .collect();
    let students = students
        .iter()
        .map(|s| student(s.id, &s.input.name, &graded, scale.as_ref()))
        .collect();
    Ok(Grades {
        students,
        assessments,
    })
}

/// Summary per student.
pub async fn summary(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Grades>> {
    Ok(Json(build(&state, &cu, id).await?))
}

fn cell(s: &str) -> String {
    let s = if s.starts_with(['=', '+', '-', '@']) {
        format!("'{s}")
    } else {
        s.to_string()
    };
    format!("\"{}\"", s.replace('"', "\"\""))
}

/// CSV (semicolon-separated, UTF-8 with BOM for spreadsheets): student, knowledge average,
/// graded, missing, then one column per participation observation.
pub async fn csv(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Response> {
    let g = build(&state, &cu, id).await?;
    let participation: Vec<&Assessment> = g
        .assessments
        .iter()
        .filter(|a| a.input.area == "participation")
        .collect();
    let mut out = String::from("\u{feff}");
    let mut head = vec![
        cell("Uczeń"),
        cell("Średnia (wiedza)"),
        cell("Ocenione"),
        cell("Brak danych"),
    ];
    head.extend(participation.iter().map(|a| cell(&a.input.title)));
    out.push_str(&head.join(";"));
    out.push('\n');
    for s in &g.students {
        let avg = s
            .knowledge
            .average
            .map(|a| format!("{a:.2}").replace('.', ","))
            .unwrap_or_default();
        let mut row = vec![
            cell(&s.name),
            cell(&avg),
            s.knowledge.graded.to_string(),
            s.knowledge.missing.to_string(),
        ];
        row.extend(
            s.participation
                .iter()
                .map(|o| cell(o.result.as_deref().unwrap_or(&o.state))),
        );
        out.push_str(&row.join(";"));
        out.push('\n');
    }
    Ok((
        [
            (CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (
                CONTENT_DISPOSITION,
                "attachment; filename=\"oceny.csv\"".to_string(),
            ),
        ],
        out,
    )
        .into_response())
}

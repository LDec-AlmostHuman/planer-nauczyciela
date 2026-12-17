//! Demo only (Phase 12): fictional class roster with needs (CR-01) and grading - an example scale
//! and assessments with entries (CR-02). Validated with the same rules as the API.

use anyhow::{Result, bail};
use domain::grading::Scale;
use domain::grading::entry::{AssessmentInput, EntryInput};
use domain::roster::StudentInput;
use serde::Deserialize;
use sqlx::PgConnection;
use uuid::Uuid;

/// Roster and grading part of the demo content file.
#[derive(Deserialize, Default)]
pub struct DemoSchool {
    #[serde(default)]
    roster_details: Vec<RosterDetail>,
    #[serde(default)]
    grading: Option<DemoGrading>,
}

#[derive(Deserialize)]
struct RosterDetail {
    index: usize,
    needs: Vec<String>,
    support: String,
    ipet: bool,
}

#[derive(Deserialize)]
struct DemoGrading {
    scale: Scale,
    assessments: Vec<DemoAssessment>,
}

#[derive(Deserialize)]
struct DemoAssessment {
    #[serde(flatten)]
    input: AssessmentInput,
    entries: Vec<DemoEntry>,
}

#[derive(Deserialize)]
struct DemoEntry {
    index: usize,
    state: String,
    #[serde(default)]
    points: Option<f64>,
    #[serde(default)]
    level: Option<i32>,
    #[serde(default)]
    grade: Option<String>,
}

/// Write the roster (from the demo names) and the grading demo.
pub async fn seed(
    tx: &mut PgConnection,
    school_id: Uuid,
    class_id: Uuid,
    names: &[String],
    demo: &DemoSchool,
) -> Result<()> {
    let mut ids = Vec::new();
    for (i, name) in names.iter().enumerate() {
        let d = demo.roster_details.iter().find(|r| r.index == i);
        let s = StudentInput {
            name: name.clone(),
            needs: d.map(|d| d.needs.clone()).unwrap_or_default(),
            support: d.map_or_else(|| "none".to_string(), |d| d.support.clone()),
            ipet: d.is_some_and(|d| d.ipet),
            note: None,
        };
        if !s.valid() {
            bail!("demo student {i} invalid");
        }
        ids.push(db::roster::add(tx, school_id, class_id, &s).await?);
    }
    let Some(g) = &demo.grading else {
        return Ok(());
    };
    if !g.scale.valid() {
        bail!("demo scale invalid");
    }
    db::grading::set_scale(tx, school_id, &g.scale).await?;
    for a in &g.assessments {
        if !a.input.valid() {
            bail!("demo assessment {} invalid", a.input.title);
        }
        let aid = db::grading::create(tx, school_id, class_id, &a.input, None).await?;
        let mut entries = Vec::new();
        for e in &a.entries {
            let Some(student_id) = ids.get(e.index).copied() else {
                bail!("demo entry index {}", e.index)
            };
            let entry = EntryInput {
                student_id,
                state: e.state.clone(),
                points: e.points,
                level: e.level,
                grade: e.grade.clone(),
                comment: None,
            };
            if !entry.valid(&a.input, Some(&g.scale)) {
                bail!("demo entry {} of {} invalid", e.index, a.input.title);
            }
            entries.push(entry);
        }
        db::grading_entries::put(tx, school_id, aid, &entries).await?;
    }
    Ok(())
}

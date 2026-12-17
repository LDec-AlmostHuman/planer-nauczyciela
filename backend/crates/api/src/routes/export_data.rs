//! Build `ExportData` from a programme and its class (shared by downloads and the public API).

use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use chrono::Utc;
use db::programmes::Programme;
use domain::ClassData;
use export::{ExportClass, ExportData, ExportLesson};

/// Assemble export data for a programme (no access checks - callers do them).
pub async fn build(state: &AppState, p: &Programme, class: &ClassData) -> ApiResult<ExportData> {
    let id = p.id;
    if p.status != "lessons_ready" {
        return Err(ApiError::bad("lessons_missing"));
    }
    let outline = p.outline.clone().ok_or(ApiError::bad("lessons_missing"))?;
    let today = (state.today)();
    let mut tx = db::tenant_tx(&state.db, p.school_id).await?;
    let lessons = db::lessons::list(&mut tx, id).await?;
    let materials = db::materials::list(&mut tx, id).await?;
    let licences = db::licences::load_verified(&mut tx, p.school_id, &state.keys).await?;
    // Phase 25 B3: a reading of the class's podstawa's lists is printed by its text.
    let lists = crate::podstawa::class_readings(&mut tx, &class.into()).await?;
    tx.commit().await?;
    let lic = licences
        .iter()
        .find(|l| l.covers(today))
        .ok_or(ApiError::LOCKED)?;
    let schedule = calendar::compute(&class.input.calendar)?;
    let zjazd = schedule
        .periods
        .first()
        .is_some_and(|x| x.kind == calendar::PeriodKind::Zjazd);
    Ok(ExportData {
        // Phase 24 E: the class's school in place of the licence's name (for an individual
        // licence, the teacher's).
        school_name: class
            .input
            .school_name
            .clone()
            .unwrap_or_else(|| lic.school_name.clone()),
        school_year: class.input.school_year.clone(),
        licence_id: lic.licence_id.to_string(),
        teacher_name: class.teacher_name.clone(),
        class: ExportClass {
            name: class.input.name.clone(),
            subject: class.input.subject.clone(),
            subject_name: class.input.subject_name.clone(),
            school_type: class.input.school_type.clone(),
            study_form: class.input.study_form.clone(),
            grade: class.input.grade,
            qualification: class.input.qualification.clone(),
            school: class.input.school_name.clone(),
        },
        period_kind: if zjazd { "zjazd".into() } else { "week".into() },
        outline,
        lessons: lessons
            .into_iter()
            .map(|l| ExportLesson {
                seq: l.seq as u32,
                period_index: l.period_index as u32,
                date: l.date,
                unit_index: l.unit_index as u32,
                topic: l.topic,
                objectives: l.objectives,
                activities: l.activities,
                homework: l.homework,
                reading_text: l
                    .reading
                    .as_deref()
                    .filter(|c| catalog::readings::reading(c).is_none())
                    .and_then(|c| domain::plan::readings::find(&lists, c))
                    .map(|(_, i)| i.text.trim_end_matches([';', '.', ',']).to_string()),
                reading: l.reading,
                edited: l.edited,
                requirements: l
                    .requirements
                    .iter()
                    .map(|r| match r.code.as_deref() {
                        Some(c) if !c.is_empty() => format!("{c} {}", r.text),
                        _ => r.text.clone(),
                    })
                    .collect(),
                culture_refs: l.culture_refs,
                cont: l.cont,
            })
            .collect(),
        materials: materials
            .into_iter()
            .map(|m| (m.unit_index as u32, m.content))
            .collect(),
        generated_at: Utc::now(),
        plan_tracking: state.config.plan_tracking,
        hours_per_week: match &class.input.calendar.pattern {
            calendar::Pattern::Weekly { per_weekday } => {
                Some(per_weekday.iter().map(|n| u32::from(*n)).sum())
            }
            _ => None,
        },
    })
}

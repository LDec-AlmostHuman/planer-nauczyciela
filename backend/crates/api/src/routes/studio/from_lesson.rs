//! "Przygotuj w studiu" on a year-plan lesson: the existing design of that lesson, or a new one
//! seeded with the lesson's topic and objectives. Phase 22 (C3): a topic of several hours is one
//! pack, linked to its first hour and as long as all its hours.

use super::access::{DesignView, load, view};
use super::designs::start;
use crate::auth::CurrentUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::class_access::{load_owned, school_of};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use domain::plan::blocks::block_of;
use domain::studio::{DesignInput, DesignSettings};
use uuid::Uuid;

/// The studio's longest lesson (`validate.rs`): 4 × 45 minutes, a topic's most hours.
const MAX_MINUTES: u16 = 180;

/// Open the studio for a year-plan lesson: the existing design, or a new one seeded with the
/// lesson's topic and objectives.
pub async fn from_lesson(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(lesson_id): Path<Uuid>,
) -> ApiResult<Json<DesignView>> {
    let school_id = school_of(&cu)?;
    let mut tx = db::tenant_tx(&state.db, school_id).await?;
    let lesson = db::lessons::get(&mut tx, lesson_id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let programme = db::programmes::get(&mut tx, lesson.programme_id)
        .await?
        .ok_or(ApiError::NOT_FOUND)?;
    let all = db::lessons::list(&mut tx, programme.id).await?;
    let cont: Vec<bool> = all.iter().map(|l| l.cont).collect();
    let hours = all
        .iter()
        .position(|l| l.id == lesson_id)
        .map_or(&all[..0], |i| &all[block_of(&cont, i)]);
    let first = hours.first().unwrap_or(&lesson);
    // A design of any hour of the topic (one made before the hours were joined, too).
    let mut existing = None;
    for h in hours {
        existing = db::studio::designs::for_lesson(&mut tx, h.id).await?;
        if existing.is_some() {
            break;
        }
    }
    tx.commit().await?;
    let class = load_owned(&state, &cu, programme.class_id).await?;
    if let Some(id) = existing
        && let Ok((sid, _)) = load(&state, &cu, id).await
    {
        return Ok(Json(view(&state, sid, id).await?));
    }
    let minutes = class
        .studio_profile
        .as_ref()
        .and_then(|p| p.lesson_minutes)
        .unwrap_or(45);
    let n = hours.len().clamp(1, 4) as u16;
    let duration = (minutes * n).min(MAX_MINUTES);
    let mut objectives: Vec<String> = Vec::new();
    for o in hours.iter().flat_map(|h| &h.objectives) {
        let line = format!("- {o}");
        if !objectives.contains(&line) {
            objectives.push(line);
        }
    }
    let objectives = objectives.join("\n");
    let intro = match hours {
        [a, .., b] => format!(
            "Temat z planu roku na {n} godz. lekcyjne (lekcje {}-{}).",
            a.seq, b.seq
        ),
        _ => "Lekcja z planu roku.".into(),
    };
    let input = DesignInput {
        class_id: Some(class.id),
        lesson_id: Some(first.id),
        subject: None,
        school_type: None,
        grade: None,
        profile: None,
        topic: first.topic.chars().take(200).collect(),
        duration,
        start_mode: "own_idea".into(),
        knowledge_level: "new".into(),
        sources_mode: "suggest".into(),
        source_ids: vec![],
        settings: DesignSettings::default(),
        notes: format!("{intro} Cele z planu:\n{objectives}")
            .chars()
            .take(4000)
            .collect(),
        student_input: None,
        clarifications: Vec::new(),
    };
    Ok(Json(start(&state, &cu, &input, None, false, false).await?))
}

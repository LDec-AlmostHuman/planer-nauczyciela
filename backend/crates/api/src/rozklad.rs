//! Phase 17: a class plan from the teacher's own rozkład (topic list) - shared by the import
//! endpoint and the demo seeding (`portalctl seed-demo`, class 2HR from the pilot teacher's real rozkład).
//! Units are the blocks ending with a test; lessons carry the topics only and are marked as the
//! teacher's (not AI's) until the AI fill.

use crate::generation::context::plan_context;
use db::lessons::LessonData;
use domain::ClassData;
use domain::generation::{Outline, assign_ranges};
use domain::plan::blocks::BLOCK_MAX;
use domain::rozklad_import::{ImportedTopic, checkpoint};
use serde::Deserialize;
use uuid::Uuid;

/// Most hours one topic of a rozkład may have (a longer one is several topics of `BLOCK_MAX`).
pub const TOPIC_HOURS_MAX: u32 = 40;

/// A topic as the teacher checked it: the text ("Temat", or "Temat (2 godz.)" as the check list
/// shows a topic of several hours), or the text with its hours (Phase 22, C3: the pilot teacher's "Temat
/// lekcji · Godziny").
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum TopicIn {
    /// The text, its hours written after it (one hour when none).
    Text(String),
    /// A topic of several hours.
    Hours {
        /// Topic.
        topic: String,
        /// Hours (1-40).
        hours: u32,
    },
}

/// Why a plan cannot be created.
#[derive(Debug, PartialEq, Eq)]
pub enum PlanError {
    /// No topics, too many or too long.
    Invalid,
    /// More topics than lesson slots in the class calendar.
    TooLong,
    /// Database or calendar failure.
    Internal,
}

/// Topics cleaned and numbered (empty lines dropped, spaces collapsed).
pub fn topics(list: &[TopicIn]) -> Vec<ImportedTopic> {
    list.iter()
        .map(|t| match t {
            TopicIn::Text(s) => {
                let (topic, hours) = domain::rozklad_import::split_hours(s);
                (topic, hours.unwrap_or(1))
            }
            TopicIn::Hours { topic, hours } => (topic.clone(), *hours),
        })
        .map(|(t, h)| (t.split_whitespace().collect::<Vec<_>>().join(" "), h))
        .filter(|(t, _)| !t.is_empty())
        .enumerate()
        .map(|(i, (t, hours))| ImportedTopic {
            seq: i as u32 + 1,
            checkpoint: checkpoint(&t),
            topic: t,
            hours,
        })
        .collect()
}

/// Hours of the whole rozkład.
pub fn total_hours(topics: &[ImportedTopic]) -> u32 {
    topics.iter().map(|t| t.hours).sum()
}

/// Create (or replace) the class plan from the topics; returns the programme id.
pub async fn create_plan(
    tx: &mut db::Tx,
    school_id: Uuid,
    class: &ClassData,
    topics: &[ImportedTopic],
    source: &str,
) -> Result<Uuid, PlanError> {
    // Phase 22 (C3): a topic of N hours is N lessons.
    let lessons = total_hours(topics);
    if topics.is_empty()
        || lessons > 400
        || topics
            .iter()
            .any(|t| t.topic.chars().count() > 300 || !(1..=TOPIC_HOURS_MAX).contains(&t.hours))
    {
        return Err(PlanError::Invalid);
    }
    let schedule = calendar::compute(&class.input.calendar).map_err(|_| PlanError::Internal)?;
    // Phase 22: without a timetable the rozkład's own hours make the plan.
    let undated = schedule.total_slots == 0;
    if !undated && lessons > schedule.total_slots {
        return Err(PlanError::TooLong);
    }
    let fail = |_| PlanError::Internal;
    let source: String = source.chars().take(200).collect();
    // Phase 22 (C4): a pasted table has no file name.
    let prompt = if source.trim().is_empty() {
        "Rozkład materiału nauczyciela wklejony jako tabela.".to_string()
    } else {
        format!("Rozkład materiału nauczyciela wczytany z pliku „{source}”.")
    };
    let start = db::programmes::Start {
        prompt: &prompt,
        reserve: 0,
        semester: "year",
        brief: &Default::default(),
        hours: undated.then_some(lessons as i32),
    };
    let pid = db::programmes::reset(tx, school_id, class.id, &start)
        .await
        .map_err(fail)?;
    db::lessons::clear(tx, pid).await.map_err(fail)?;
    let programme = db::programmes::get(tx, pid)
        .await
        .map_err(fail)?
        .ok_or(PlanError::Internal)?;
    let (ctx, slots) = plan_context(class, &schedule, &programme);
    let mut units = domain::rozklad_units::units(topics);
    assign_ranges(&mut units, &ctx);
    let summary = format!("Rozkład materiału nauczyciela: {lessons} godzin.");
    let outline = Outline {
        summary,
        units: units.clone(),
    };
    db::programmes::set_outline(tx, pid, &outline, "lessons_ready")
        .await
        .map_err(fail)?;
    // One lesson per hour; hours 2..N continue the topic (a topic longer than `BLOCK_MAX` hours
    // becomes several topics of the same name).
    let hours = topics
        .iter()
        .flat_map(|t| (0..t.hours).map(move |h| (t, !(h as usize).is_multiple_of(BLOCK_MAX))));
    for ((seq, (t, cont)), slot) in (1u32..).zip(hours).zip(&slots) {
        let unit = units
            .iter()
            .find(|u| (u.from_seq..=u.to_seq).contains(&seq))
            .map_or(1, |u| u.index as i32);
        let data = LessonData {
            topic: &t.topic,
            objectives: &[],
            activities: "",
            homework: None,
            reading: None,
            requirements: &[],
            culture_refs: &[],
        };
        db::lessons::put_generated(
            tx,
            school_id,
            pid,
            seq as i32,
            slot.period as i32,
            slot.date,
            unit,
            cont,
            &data,
        )
        .await
        .map_err(fail)?;
    }
    db::lesson_plan::mark_imported(tx, pid)
        .await
        .map_err(fail)?;
    // 2026-12-11: imported again ("Zastąp"), the studio designs find their topics' lessons.
    db::studio::relink::relink(tx, class.id, pid)
        .await
        .map_err(fail)?;
    Ok(pid)
}

//! Input data for exports (assembled by the API from the database).

use chrono::{DateTime, NaiveDate, Utc};
use domain::generation::Outline;
use domain::materials::UnitMaterials;
use serde::Serialize;

/// Class facts (codes; documents translate them with `catalog::pl`).
#[derive(Debug, Clone, Serialize)]
pub struct ExportClass {
    /// Class name, e.g. 4TR.
    pub name: String,
    /// Subject code.
    pub subject: String,
    /// Phase 21: the teacher's own name of the subject; documents prefer it.
    pub subject_name: Option<String>,
    /// School type code.
    pub school_type: String,
    /// Form of study code.
    pub study_form: String,
    /// Grade.
    pub grade: u8,
    /// Qualification code.
    pub qualification: Option<String>,
    /// Phase 24 E: the class's school ("Szkoła"), first in the class line when set.
    pub school: Option<String>,
}

/// One lesson.
#[derive(Debug, Clone, Serialize)]
pub struct ExportLesson {
    /// Global number.
    pub seq: u32,
    /// Week / zjazd index.
    pub period_index: u32,
    /// Date; none in a plan without a timetable (Phase 22).
    pub date: Option<NaiveDate>,
    /// Unit index.
    pub unit_index: u32,
    /// Topic.
    pub topic: String,
    /// Objectives.
    pub objectives: Vec<String>,
    /// Course of the lesson.
    pub activities: String,
    /// Homework.
    pub homework: Option<String>,
    /// Set reading code.
    pub reading: Option<String>,
    /// Phase 25 B3: the text of a reading the class's podstawa lists and the catalogue has not
    /// ("Jan Parandowski, Mitologia, część I: Grecja"); none for a catalogue reading.
    pub reading_text: Option<String>,
    /// Edited by the teacher.
    pub edited: bool,
    /// Requirements of the podstawa ("I.1.1 text"), Phase 16.
    pub requirements: Vec<String>,
    /// References to culture and pop culture, Phase 16.
    pub culture_refs: Vec<String>,
    /// Phase 22 (C3): continues the topic of the lesson before (hour 2..N of a topic).
    pub cont: bool,
}

/// Everything an export needs.
#[derive(Debug, Clone, Serialize)]
pub struct ExportData {
    /// School name (from the licence).
    pub school_name: String,
    /// School year id.
    pub school_year: String,
    /// Licence id (tracing).
    pub licence_id: String,
    /// Teacher's name.
    pub teacher_name: String,
    /// Class facts.
    pub class: ExportClass,
    /// `week` or `zjazd`.
    pub period_kind: String,
    /// Year outline.
    pub outline: Outline,
    /// Lessons in order.
    pub lessons: Vec<ExportLesson>,
    /// Unit materials (unit index, content); empty until generated.
    pub materials: Vec<(u32, UnitMaterials)>,
    /// Export time.
    pub generated_at: DateTime<Utc>,
    /// Plan tracking on (dates, weeks/zjazdy in the documents); Phase 16: off by default - the
    /// rozkład is topics and hours, not days (the pilot teacher).
    pub plan_tracking: bool,
    /// Lessons per week of a weekly timetable (Phase 17, header of the pilot teacher's rozkład); None for zjazdy.
    pub hours_per_week: Option<u32>,
}

impl ExportLesson {
    /// The date as printed ("-" in a plan without a timetable, Phase 22).
    pub fn date_text(&self) -> String {
        self.date
            .map_or_else(|| "-".into(), |d| d.format("%d.%m.%Y").to_string())
    }
}

impl ExportData {
    /// "Tydzień" / "Zjazd" label prefix.
    pub fn period_word(&self) -> &'static str {
        if self.period_kind == "zjazd" {
            "Zjazd"
        } else {
            "Tydzień"
        }
    }

    /// Short class description for headers.
    pub fn class_line(&self) -> String {
        let c = &self.class;
        let mut s = format!(
            "Klasa {} ({}, {}, klasa {}) - {}",
            c.name,
            catalog::pl::school_type(&c.school_type),
            catalog::pl::study_form(&c.study_form),
            c.grade,
            catalog::pl::class_subject(&c.subject, c.subject_name.as_deref())
        );
        if let Some(q) = &c.qualification {
            s.push_str(&format!(" - {}", catalog::pl::qualification(q)));
        }
        match &c.school {
            Some(school) => format!("{school} | {s}"),
            None => s,
        }
    }

    /// Units with materials, in outline order: (index, title, materials).
    pub fn units_with_materials(&self) -> Vec<(u32, &str, &UnitMaterials)> {
        self.outline
            .units
            .iter()
            .filter_map(|u| {
                self.materials
                    .iter()
                    .find(|(i, _)| *i == u.index)
                    .map(|(_, m)| (u.index, u.title.as_str(), m))
            })
            .collect()
    }

    /// Topic with the set reading appended, e.g. "Inwokacja (lektura: Pan Tadeusz - Adam Mickiewicz)";
    /// Phase 25 B3: a reading of the podstawa's lists by its text.
    pub fn topic_with_reading(l: &ExportLesson) -> String {
        let label = l.reading.as_deref().and_then(catalog::readings::label);
        match label.or_else(|| l.reading_text.clone()) {
            Some(r) => format!("{} (lektura: {r})", l.topic),
            None => l.topic.clone(),
        }
    }

    /// Title of a unit by index.
    pub fn unit_title(&self, index: u32) -> &str {
        self.outline
            .units
            .iter()
            .find(|u| u.index == index)
            .map_or("", |u| u.title.as_str())
    }
}

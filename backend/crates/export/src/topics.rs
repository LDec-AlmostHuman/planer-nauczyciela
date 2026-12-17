//! Phase 22 (C3, the pilot teacher's rozkład "Temat · 2 godz."): the plan's lessons grouped by topic. A topic
//! of N hours is N lessons, hours 2..N marked `cont`. Rozkłady print one row per topic with its
//! hours; dated lists and konspekty keep one entry per hour, the further hours marked "(cd.)".

use crate::{ExportData, ExportLesson};

/// One topic: its hours (lessons in order, at least one).
pub struct Topic<'a> {
    /// The hours.
    pub hours: &'a [ExportLesson],
}

impl Topic<'_> {
    /// The first hour (topic, reading, unit).
    pub fn first(&self) -> &ExportLesson {
        &self.hours[0]
    }

    /// Lesson numbers: "5." or "5-6.".
    pub fn number(&self) -> String {
        match self.hours {
            [one] => format!("{}.", one.seq),
            [a, .., b] => format!("{}-{}.", a.seq, b.seq),
            [] => String::new(),
        }
    }

    /// The topic, with " (2 godz.)" when it has several hours (the pilot teacher's two-column rozkład).
    pub fn topic_with_hours(&self) -> String {
        let t = ExportData::topic_with_reading(self.first());
        match self.hours.len() {
            1 => t,
            n => format!("{t} ({n} godz.)"),
        }
    }

    /// Objectives of all hours, each once.
    pub fn objectives(&self) -> Vec<String> {
        once(self.hours.iter().flat_map(|l| &l.objectives))
    }

    /// Requirements of all hours, each once.
    pub fn requirements(&self) -> Vec<String> {
        once(self.hours.iter().flat_map(|l| &l.requirements))
    }

    /// Culture references of all hours, each once.
    pub fn culture_refs(&self) -> Vec<String> {
        once(self.hours.iter().flat_map(|l| &l.culture_refs))
    }
}

fn once<'a>(items: impl Iterator<Item = &'a String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for s in items {
        if !out.contains(s) {
            out.push(s.clone());
        }
    }
    out
}

impl ExportData {
    /// Topics of the plan in order.
    pub fn topics(&self) -> Vec<Topic<'_>> {
        let cont: Vec<bool> = self.lessons.iter().map(|l| l.cont).collect();
        domain::plan::blocks::ranges(&cont)
            .into_iter()
            .map(|r| Topic {
                hours: &self.lessons[r],
            })
            .collect()
    }

    /// One hour as listed with its date or konspekt: "Temat (cd.)" for hours 2..N.
    pub fn hour_topic(l: &ExportLesson) -> String {
        let t = Self::topic_with_reading(l);
        if l.cont { format!("{t} (cd.)") } else { t }
    }
}

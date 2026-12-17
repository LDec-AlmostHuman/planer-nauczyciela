//! Calendar of lessons as all-day events (no bell schedule yet).

use crate::{AI_NOTICE, ExportData};
use icalendar::{Calendar, Component, Event, EventLike};

/// Build `lekcje.ics`.
pub fn lessons_ics(d: &ExportData) -> Vec<u8> {
    let mut cal = Calendar::new();
    cal.name(&format!(
        "{} - {}",
        d.class.name,
        catalog::pl::class_subject(&d.class.subject, d.class.subject_name.as_deref())
    ));
    // Phase 22: a lesson without a date (no timetable yet) has no event.
    for (l, date) in d.lessons.iter().filter_map(|l| l.date.map(|x| (l, x))) {
        let ev = Event::new()
            .uid(&format!(
                "{}-{}-{}@planer-nauczyciela",
                d.licence_id, d.class.name, l.seq
            ))
            .summary(&format!("{} {}: {}", d.class.name, l.seq, l.topic))
            .description(&format!(
                "Dział {}: {}\n{}\n\n{}",
                l.unit_index,
                d.unit_title(l.unit_index),
                l.objectives.join("\n"),
                AI_NOTICE
            ))
            .all_day(date)
            .done();
        cal.push(ev);
    }
    cal.done().to_string().into_bytes()
}

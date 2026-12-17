//! Phase 22 (C2, 2026-12-10): the slots a plan is laid on.
//!
//! A class with lessons in its calendar gives the calendar's slots in the plan's semester, minus
//! the lost ones (as since Phase 10). A class without a timetable - the pilot teacher's prototype has none, a
//! class there is "Liczba godzin w semestrze" - gives the hours the teacher entered as numbered
//! slots without dates. Lesson number = slot number either way, so the outline, reflow, repeat
//! and remove work the same; only what needs a date (postponing a slot, iCal) waits for a
//! timetable.

use super::{LostSlot, PlanSlot, all_slots, available_slots, semester};
use calendar::{CalendarInput, Schedule};

/// The slots of a plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slots {
    /// Every slot of the semester (lost ones included); the hours without a timetable.
    pub total: usize,
    /// The slots lessons are laid on, in order.
    pub avail: Vec<PlanSlot>,
    /// The calendar gives dates (else the lessons have numbers only).
    pub dated: bool,
}

/// The slots of a plan in `semester`; `hours` - the teacher's hours, used when the calendar has
/// no lessons in the semester.
pub fn of(
    cal: &CalendarInput,
    schedule: &Schedule,
    semester: &str,
    lost: &[LostSlot],
    hours: Option<u32>,
) -> Slots {
    let window = semester::window(cal, semester);
    let total = semester::in_window(all_slots(schedule), window).len();
    if total == 0 {
        let n = usize::try_from(hours.unwrap_or(0)).unwrap_or(0);
        return Slots {
            total: n,
            avail: vec![PlanSlot::UNDATED; n],
            dated: false,
        };
    }
    Slots {
        total,
        avail: semester::in_window(available_slots(schedule, lost), window),
        dated: true,
    }
}

/// Every lesson's slot when the calendar changed (a class saved): as many as fit, the rest
/// without a date - the plan says how many do not fit rather than refusing the class.
pub fn lay(lessons: usize, slots: &[PlanSlot]) -> Vec<PlanSlot> {
    (0..lessons)
        .map(|i| slots.get(i).copied().unwrap_or(PlanSlot::UNDATED))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use calendar::{Pattern, compute};
    use chrono::NaiveDate;

    fn cal(per_weekday: [u8; 7]) -> CalendarInput {
        CalendarInput {
            start: NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(),
            end: NaiveDate::from_ymd_opt(2027, 6, 25).unwrap(),
            pattern: Pattern::Weekly { per_weekday },
            breaks: Vec::new(),
        }
    }

    #[test]
    fn test_a_class_without_a_timetable_has_numbered_hours() {
        let c = cal([0; 7]);
        let s = of(&c, &compute(&c).unwrap(), "I", &[], Some(30));
        assert!(!s.dated);
        assert_eq!(s.total, 30);
        assert_eq!(s.avail.len(), 30);
        assert!(s.avail.iter().all(|x| x.date.is_none() && x.period == 0));
        // No hours given: no slots (the plan asks for them).
        assert_eq!(of(&c, &compute(&c).unwrap(), "I", &[], None).total, 0);
    }

    #[test]
    fn test_a_timetable_gives_dates_and_the_hours_are_not_used() {
        let c = cal([2, 0, 0, 0, 0, 0, 0]);
        let s = of(&c, &compute(&c).unwrap(), "year", &[], Some(5));
        assert!(s.dated);
        assert!(s.total > 5);
        assert!(s.avail.iter().all(|x| x.date.is_some()));
    }

    #[test]
    fn test_lessons_beyond_the_calendar_stay_undated() {
        let c = cal([1, 0, 0, 0, 0, 0, 0]);
        let s = of(&c, &compute(&c).unwrap(), "year", &[], None);
        let laid = lay(s.avail.len() + 3, &s.avail);
        assert_eq!(laid.len(), s.avail.len() + 3);
        assert!(laid[..s.avail.len()].iter().all(|x| x.date.is_some()));
        assert!(
            laid[s.avail.len()..]
                .iter()
                .all(|x| *x == PlanSlot::UNDATED)
        );
    }
}

//! Phase 21 (plan I, the pilot teacher: "Utwórz nowy rozkład - ... Przedmiot, Semestr, Łączna liczba godzin,
//! Zakres materiału, Dodatkowe założenia"): a plan for the whole year or for one semester. A
//! semester is a window of the class calendar; the plan's lessons are laid only on the slots in
//! it, so every place that reads the plan's slots goes through `in_window`.
//!
//! Each school's statute sets the day semester I ends, so the boundary here is the usual one: 1
//! February, or the first day of the ferie when they start earlier (in the voivodeships with
//! ferie in January, semester I ends before them). A class that starts in February (adult and
//! vocational schools) has its semester II from 1 September.

use super::PlanSlot;
use calendar::{BreakKind, CalendarInput};
use chrono::{Datelike, Days, NaiveDate};
use serde::{Deserialize, Serialize};

/// Semester codes: the whole year, semester I, semester II.
pub const SEMESTERS: [&str; 3] = ["year", "I", "II"];

/// Longest "Zakres materiału" and "Dodatkowe założenia".
pub const BRIEF_MAX: usize = 2000;

/// What the teacher wrote in "Utwórz nowy rozkład".
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanBrief {
    /// "Zakres materiału", e.g. "strategia komunikacji marki, badania marketingowe ...".
    #[serde(default)]
    pub scope: String,
    /// "Dodatkowe założenia".
    #[serde(default)]
    pub assumptions: String,
}

/// First day of semester II of this calendar.
pub fn second_start(input: &CalendarInput) -> NaiveDate {
    let year = input.start.year();
    let feb = NaiveDate::from_ymd_opt(year + 1, 2, 1);
    let sep = NaiveDate::from_ymd_opt(year, 9, 1);
    // The first 1 February or 1 September after the start of classes.
    let date = [sep, feb]
        .into_iter()
        .flatten()
        .filter(|d| *d > input.start)
        .min()
        .unwrap_or(input.end);
    if date.month() != 2 {
        return date;
    }
    input
        .breaks
        .iter()
        .filter(|b| b.kind == BreakKind::Ferie && b.from > input.start && b.from < date)
        .map(|b| b.from)
        .min()
        .unwrap_or(date)
}

/// (first day, last day) of the semester; the whole calendar for `year` or an unknown code.
/// Phase 22 (2026-12-10): semester I ends with the calendar when the calendar ends first (the
/// form showed "1.09.2026 - 31.01.2027" for a September block that ends on 9 October); a
/// semester the calendar ends before has no days (`has_days`).
pub fn window(input: &CalendarInput, semester: &str) -> (NaiveDate, NaiveDate) {
    let second = second_start(input);
    match semester {
        "I" => (
            input.start,
            second
                .checked_sub_days(Days::new(1))
                .unwrap_or(second)
                .min(input.end),
        ),
        "II" => (second, input.end),
        _ => (input.start, input.end),
    }
}

/// Whether the semester has any day in the calendar (semester II of a calendar that ends before
/// February has none - the form leaves it out and a request for it is refused).
pub fn has_days(input: &CalendarInput, semester: &str) -> bool {
    let (from, to) = window(input, semester);
    from <= to
}

/// Only the slots within the window.
pub fn in_window(slots: Vec<PlanSlot>, (from, to): (NaiveDate, NaiveDate)) -> Vec<PlanSlot> {
    slots
        .into_iter()
        .filter(|s| s.date.is_some_and(|d| d >= from && d <= to))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use calendar::{Break, Pattern, compute};

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn input(
        start: NaiveDate,
        end: NaiveDate,
        ferie: Option<(NaiveDate, NaiveDate)>,
    ) -> CalendarInput {
        CalendarInput {
            start,
            end,
            pattern: Pattern::Weekly {
                per_weekday: [1, 0, 0, 0, 1, 0, 0],
            },
            breaks: ferie
                .map(|(from, to)| Break {
                    from,
                    to,
                    kind: BreakKind::Ferie,
                    code: None,
                    label: None,
                })
                .into_iter()
                .collect(),
        }
    }

    #[test]
    fn test_semester_boundary_follows_the_ferie_or_1_february() {
        // Ferie from 18 January: semester I ends before them.
        let jan = input(
            d(2026, 9, 1),
            d(2027, 6, 25),
            Some((d(2027, 1, 18), d(2027, 1, 31))),
        );
        assert_eq!(second_start(&jan), d(2027, 1, 18));
        assert_eq!(window(&jan, "I"), (d(2026, 9, 1), d(2027, 1, 17)));
        // Ferie in February: semester II from 1 February.
        let feb = input(
            d(2026, 9, 1),
            d(2027, 6, 25),
            Some((d(2027, 2, 15), d(2027, 2, 28))),
        );
        assert_eq!(window(&feb, "II"), (d(2027, 2, 1), d(2027, 6, 25)));
        assert_eq!(window(&feb, "year"), (d(2026, 9, 1), d(2027, 6, 25)));
        // A class starting in February: semester II from 1 September.
        let adult = input(d(2027, 2, 1), d(2028, 1, 28), None);
        assert_eq!(second_start(&adult), d(2027, 9, 1));
    }

    #[test]
    fn test_a_calendar_ending_before_february_has_no_semester_two() {
        // The demo 4A: a September block that ends on 9 October.
        let block = input(d(2026, 9, 1), d(2026, 10, 9), None);
        assert_eq!(window(&block, "I"), (d(2026, 9, 1), d(2026, 10, 9)));
        assert!(has_days(&block, "year") && has_days(&block, "I"));
        assert!(!has_days(&block, "II"));
        let all = crate::plan::all_slots(&compute(&block).unwrap());
        assert!(in_window(all, window(&block, "II")).is_empty());
    }

    #[test]
    fn test_the_two_semesters_split_the_year_without_a_gap() {
        let c = input(
            d(2026, 9, 1),
            d(2027, 6, 25),
            Some((d(2027, 1, 18), d(2027, 1, 31))),
        );
        let all = crate::plan::all_slots(&compute(&c).unwrap());
        let first = in_window(all.clone(), window(&c, "I"));
        let second = in_window(all.clone(), window(&c, "II"));
        assert_eq!(first.len() + second.len(), all.len());
        assert!(first.last().unwrap().date < Some(d(2027, 1, 18)));
        assert!(
            second.first().unwrap().date >= Some(d(2027, 2, 1)),
            "nothing during the ferie"
        );
    }
}

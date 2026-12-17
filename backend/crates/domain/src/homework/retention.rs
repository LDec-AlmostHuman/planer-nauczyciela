//! Phase 23 Stage 2, step H6 (the user, 2026-12-11: "teacher should approve deleting it, so
//! automatic, but needs to mention it. Otherwise it stays and when logged in should remind every 30
//! days."): when the teacher is asked whether to delete a class's pupil data - register numbers,
//! PINs, homework, hand-ins and grades. Planer never deletes them by itself.

use chrono::{Days, NaiveDate};

/// Days after the school year's end (31 August) before the first question.
pub const AFTER_YEAR_DAYS: u64 = 60;
/// Days until the question comes back after "Zostaw".
pub const REMIND_DAYS: u64 = 30;

/// The first day of the question: 31 August of the school year's end + 60 days ("2026/2027" ->
/// 30.10.2027). None for a school year that cannot be read.
pub fn due_from(school_year: &str) -> Option<NaiveDate> {
    let end: i32 = school_year.split('/').nth(1)?.trim().parse().ok()?;
    NaiveDate::from_ymd_opt(end, 8, 31)?.checked_add_days(Days::new(AFTER_YEAR_DAYS))
}

/// Whether the teacher is asked today: from the first day, or - after "Zostaw" - from the reminder.
pub fn is_due(school_year: &str, remind_after: Option<NaiveDate>, today: NaiveDate) -> bool {
    match remind_after {
        Some(d) => today >= d,
        None => due_from(school_year).is_some_and(|d| today >= d),
    }
}

/// The day the question comes back after "Zostaw".
pub fn next_reminder(today: NaiveDate) -> NaiveDate {
    today
        .checked_add_days(Days::new(REMIND_DAYS))
        .unwrap_or(today)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn test_the_question_comes_60_days_after_the_school_year() {
        assert_eq!(due_from("2026/2027"), Some(d(2027, 10, 30)));
        assert_eq!(due_from("2026"), None);
        assert_eq!(due_from("abc/def"), None);
        assert!(!is_due("2026/2027", None, d(2027, 10, 29)));
        assert!(is_due("2026/2027", None, d(2027, 10, 30)));
        assert!(
            !is_due("bad", None, d(2040, 1, 1)),
            "never asked for a year that cannot be read"
        );
    }

    #[test]
    fn test_kept_comes_back_30_days_later() {
        let kept = next_reminder(d(2027, 10, 30));
        assert_eq!(kept, d(2027, 11, 29));
        assert!(!is_due("2026/2027", Some(kept), d(2027, 11, 28)));
        assert!(is_due("2026/2027", Some(kept), d(2027, 11, 29)));
    }
}

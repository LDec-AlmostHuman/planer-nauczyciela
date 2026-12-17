//! Clock-tamper guard: refuse when the system date moves back before the last seen date.

use chrono::NaiveDate;

/// Allowed backwards drift in days (time zones, NTP corrections).
pub const TOLERANCE_DAYS: i64 = 1;

/// Result of a clock check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockCheck {
    /// Clock is plausible; store `last_seen` for the next check.
    Ok {
        /// New value to persist.
        last_seen: NaiveDate,
    },
    /// Clock moved backwards beyond tolerance - treat as locked until reset by an admin command.
    Tampered {
        /// Highest date seen so far.
        last_seen: NaiveDate,
    },
}

/// Compare today with the highest date seen so far.
pub fn check_clock(today: NaiveDate, last_seen: Option<NaiveDate>) -> ClockCheck {
    match last_seen {
        Some(seen) if (seen - today).num_days() > TOLERANCE_DAYS => {
            ClockCheck::Tampered { last_seen: seen }
        }
        Some(seen) => ClockCheck::Ok {
            last_seen: seen.max(today),
        },
        None => ClockCheck::Ok { last_seen: today },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2027, m, day).unwrap()
    }

    #[test]
    fn test_first_check_stores_today() {
        assert_eq!(
            check_clock(d(1, 5), None),
            ClockCheck::Ok { last_seen: d(1, 5) }
        );
    }

    #[test]
    fn test_forward_clock_advances_last_seen() {
        assert_eq!(
            check_clock(d(1, 9), Some(d(1, 5))),
            ClockCheck::Ok { last_seen: d(1, 9) }
        );
    }

    #[test]
    fn test_one_day_back_is_tolerated() {
        assert_eq!(
            check_clock(d(1, 4), Some(d(1, 5))),
            ClockCheck::Ok { last_seen: d(1, 5) }
        );
    }

    #[test]
    fn test_clock_moved_back_is_tampered() {
        assert_eq!(
            check_clock(d(1, 1), Some(d(1, 5))),
            ClockCheck::Tampered { last_seen: d(1, 5) }
        );
    }
}

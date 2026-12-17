//! Phase 23 Stage 2, step H3: when pupils can do a homework - the window the teacher gives
//! (from - until), an optional time limit counted from the pupil's own start, and the server's
//! deadline that the pupil's countdown shows.

use chrono::{DateTime, Duration, Utc};

/// Longest time limit, in minutes.
pub const MAX_MINUTES: i16 = 300;

/// Longest window, in days.
pub const MAX_DAYS: i64 = 120;

/// Seconds after the deadline in which a last save still counts (a slow connection).
pub const GRACE_SECONDS: i64 = 30;

/// A time limit Planer accepts (none, or 1-300 minutes).
pub fn valid_minutes(minutes: Option<i16>) -> bool {
    minutes.is_none_or(|m| (1..=MAX_MINUTES).contains(&m))
}

/// The window of a homework given to the class: both ends, the end after the start and still
/// ahead, at most `MAX_DAYS` long; and a valid time limit. The error code otherwise.
pub fn check(
    opens: Option<DateTime<Utc>>,
    closes: Option<DateTime<Utc>>,
    minutes: Option<i16>,
    now: DateTime<Utc>,
) -> Result<(), &'static str> {
    if !valid_minutes(minutes) {
        return Err("invalid_minutes");
    }
    match (opens, closes) {
        (Some(o), Some(c)) if c > o && c > now && c - o <= Duration::days(MAX_DAYS) => Ok(()),
        _ => Err("invalid_window"),
    }
}

/// Where a homework stands for pupils now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Not given, or before `opens_at`.
    NotYet,
    /// Pupils can start and work.
    Open,
    /// After `closes_at`.
    Closed,
}

/// The homework's phase for pupils.
pub fn phase(
    given: bool,
    opens: Option<DateTime<Utc>>,
    closes: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> Phase {
    match (given, opens, closes) {
        (true, Some(o), Some(c)) if now >= o && now < c => Phase::Open,
        (true, Some(_), Some(c)) if now >= c => Phase::Closed,
        _ => Phase::NotYet,
    }
}

/// A pupil's deadline: the start plus the time limit, never after the window's end.
pub fn due_at(
    started: DateTime<Utc>,
    closes: DateTime<Utc>,
    minutes: Option<i16>,
) -> DateTime<Utc> {
    minutes.map_or(closes, |m| {
        (started + Duration::minutes(m.into())).min(closes)
    })
}

/// Seconds left until `due` (0 when past) - what the pupil's countdown starts from.
pub fn seconds_left(due: DateTime<Utc>, now: DateTime<Utc>) -> i64 {
    (due - now).num_seconds().max(0)
}

/// A save or a hand-in still counts: before the deadline, or within the grace after it.
pub fn in_time(due: DateTime<Utc>, now: DateTime<Utc>) -> bool {
    now <= due + Duration::seconds(GRACE_SECONDS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn at(h: u32, m: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 10, 1, h, m, 0).unwrap()
    }

    #[test]
    fn test_the_window_and_the_time_limit() {
        let now = at(8, 0);
        assert_eq!(check(Some(at(8, 0)), Some(at(9, 0)), Some(45), now), Ok(()));
        assert_eq!(
            check(Some(at(7, 0)), Some(at(7, 30)), None, now),
            Err("invalid_window"),
            "already over"
        );
        assert_eq!(
            check(Some(at(9, 0)), Some(at(8, 30)), None, now),
            Err("invalid_window")
        );
        assert_eq!(
            check(None, Some(at(9, 0)), None, now),
            Err("invalid_window")
        );
        assert_eq!(
            check(Some(now), Some(now + Duration::days(121)), None, now),
            Err("invalid_window")
        );
        assert_eq!(
            check(Some(now), Some(at(9, 0)), Some(0), now),
            Err("invalid_minutes")
        );
        assert_eq!(
            check(Some(now), Some(at(9, 0)), Some(301), now),
            Err("invalid_minutes")
        );
    }

    #[test]
    fn test_phase_deadline_and_grace() {
        let (o, c) = (Some(at(8, 0)), Some(at(10, 0)));
        assert_eq!(phase(false, o, c, at(9, 0)), Phase::NotYet);
        assert_eq!(phase(true, o, c, at(7, 59)), Phase::NotYet);
        assert_eq!(phase(true, o, c, at(8, 0)), Phase::Open);
        assert_eq!(phase(true, o, c, at(10, 0)), Phase::Closed);
        // 45 minutes from the start, but never after the window's end.
        assert_eq!(due_at(at(8, 30), at(10, 0), Some(45)), at(9, 15));
        assert_eq!(due_at(at(9, 40), at(10, 0), Some(45)), at(10, 0));
        assert_eq!(due_at(at(9, 40), at(10, 0), None), at(10, 0));
        assert_eq!(seconds_left(at(9, 15), at(9, 0)), 900);
        assert_eq!(seconds_left(at(9, 15), at(9, 20)), 0);
        assert!(in_time(at(9, 15), at(9, 15) + Duration::seconds(30)));
        assert!(!in_time(at(9, 15), at(9, 15) + Duration::seconds(31)));
    }
}

use super::*;
use crate::defaults::{Cohort, DefaultsReq, defaults_for};

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn weekly(
    start: NaiveDate,
    end: NaiveDate,
    per_weekday: [u8; 7],
    breaks: Vec<Break>,
) -> CalendarInput {
    CalendarInput {
        start,
        end,
        pattern: Pattern::Weekly { per_weekday },
        breaks,
    }
}

fn brk(from: NaiveDate, to: NaiveDate, kind: BreakKind) -> Break {
    Break {
        from,
        to,
        kind,
        code: None,
        label: None,
    }
}

#[test]
fn test_two_full_weeks_mon_wed() {
    let s = compute(&weekly(
        d(2026, 9, 7),
        d(2026, 9, 18),
        [1, 0, 1, 0, 0, 0, 0],
        vec![],
    ))
    .unwrap();
    assert_eq!(s.total_slots, 4);
    assert_eq!(s.teaching_periods, 2);
    assert_eq!(s.periods[1].slots[0].date, d(2026, 9, 14));
    assert_eq!(s.periods[1].slots[0].seq, 3);
    assert_eq!(s.periods[1].slots[0].n, 1);
}

#[test]
fn test_partial_first_week_starting_tuesday() {
    let s = compute(&weekly(
        d(2026, 9, 1),
        d(2026, 9, 4),
        [1, 1, 1, 1, 1, 0, 0],
        vec![],
    ))
    .unwrap();
    assert_eq!(s.total_slots, 4);
    assert_eq!(s.periods[0].start, d(2026, 8, 31));
}

#[test]
fn test_two_lessons_same_day_get_two_slots() {
    let s = compute(&weekly(
        d(2026, 9, 7),
        d(2026, 9, 7),
        [2, 0, 0, 0, 0, 0, 0],
        vec![],
    ))
    .unwrap();
    assert_eq!(
        s.periods[0].slots.iter().map(|x| x.n).collect::<Vec<_>>(),
        vec![1, 2]
    );
}

#[test]
fn test_full_break_week_is_not_numbered() {
    let breaks = vec![
        brk(d(2026, 12, 23), d(2026, 12, 31), BreakKind::Christmas),
        brk(d(2027, 1, 1), d(2027, 1, 1), BreakKind::Holiday),
    ];
    let s = compute(&weekly(
        d(2026, 12, 14),
        d(2027, 1, 8),
        [1, 0, 0, 0, 1, 0, 0],
        breaks,
    ))
    .unwrap();
    // Weeks: 14.12 (Mon+Fri), 21.12 (Mon only), 28.12 (all off), 4.01 (Mon+Fri).
    assert_eq!(s.calendar_weeks, 4);
    assert_eq!(s.teaching_periods, 3);
    assert_eq!(s.total_slots, 5);
    assert_eq!(s.periods[2].start, d(2027, 1, 4));
    assert_eq!(s.periods[2].index, 3);
    assert_eq!(s.skipped.len(), 3);
}

#[test]
fn test_zjazd_groups_weekend_days() {
    let sessions = vec![
        Session {
            date: d(2026, 9, 12),
            hours: 6,
        },
        Session {
            date: d(2026, 9, 13),
            hours: 5,
        },
        Session {
            date: d(2026, 9, 26),
            hours: 6,
        },
        Session {
            date: d(2026, 9, 27),
            hours: 0,
        },
    ];
    let input = CalendarInput {
        start: d(2026, 9, 1),
        end: d(2026, 9, 30),
        pattern: Pattern::Zjazd { sessions },
        breaks: vec![],
    };
    let s = compute(&input).unwrap();
    assert_eq!(s.teaching_periods, 2);
    assert_eq!(s.periods[0].kind, PeriodKind::Zjazd);
    assert_eq!(s.periods[0].slots.len(), 11);
    assert_eq!(
        (s.periods[0].start, s.periods[0].end),
        (d(2026, 9, 12), d(2026, 9, 13))
    );
    assert_eq!(s.total_slots, 17);
}

#[test]
fn test_invalid_range_and_pattern() {
    let back = weekly(d(2026, 9, 10), d(2026, 9, 1), [1, 0, 0, 0, 0, 0, 0], vec![]);
    assert_eq!(compute(&back), Err(CalendarError::InvalidRange));
    let too_many = weekly(
        d(2026, 9, 1),
        d(2026, 9, 10),
        [13, 0, 0, 0, 0, 0, 0],
        vec![],
    );
    assert_eq!(compute(&too_many), Err(CalendarError::InvalidPattern));
}

#[test]
fn test_client_example_mazowieckie_graduating_four_per_week() {
    let def = defaults_for(&DefaultsReq {
        school_year: "2026/2027".into(),
        voivodeship: "mazowieckie".into(),
        cohort: Cohort::Sep,
        graduating: true,
        school_type: Some("lo".into()),
    })
    .unwrap();
    let s = compute(&weekly(
        def.start,
        def.end,
        [1, 1, 0, 1, 1, 0, 0],
        def.breaks.clone(),
    ))
    .unwrap();
    // 1.09.2026 - 30.04.2027: 35 calendar weeks; the week of 28.12 and both ferie weeks have
    // no lessons, holidays and the Easter break remove single days. Cross-checked by an
    // independent day count: 32 teaching weeks, 121 lessons.
    assert_eq!(s.calendar_weeks, 35);
    assert_eq!(s.teaching_periods, 32);
    assert_eq!(s.total_slots, 121);
    let all: Vec<_> = s.periods.iter().flat_map(|p| p.slots.iter()).collect();
    assert!(
        all.iter()
            .all(|x| !def.breaks.iter().any(|b| b.contains(x.date)))
    );
    assert!(
        all.windows(2)
            .all(|w| w[0].seq + 1 == w[1].seq && w[0].date <= w[1].date)
    );
}

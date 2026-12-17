//! Turns teacher input into numbered periods with dated lesson slots.

use crate::error::CalendarError;
use crate::model::*;
use chrono::{Datelike, Duration, NaiveDate};

/// Longest accepted range (a school year plus margin).
pub const MAX_DAYS: i64 = 400;
/// Maximum lessons per day.
pub const MAX_PER_DAY: u8 = 12;

fn monday(d: NaiveDate) -> NaiveDate {
    d - Duration::days(i64::from(d.weekday().num_days_from_monday()))
}

fn break_kind(d: NaiveDate, breaks: &[Break]) -> Option<BreakKind> {
    breaks.iter().find(|b| b.contains(d)).map(|b| b.kind)
}

/// Compute the schedule.
pub fn compute(input: &CalendarInput) -> Result<Schedule, CalendarError> {
    let days = (input.end - input.start).num_days();
    if !(0..=MAX_DAYS).contains(&days) {
        return Err(CalendarError::InvalidRange);
    }
    let calendar_weeks = ((monday(input.end) - monday(input.start)).num_days() / 7 + 1) as u32;
    let mut out = Schedule {
        periods: Vec::new(),
        total_slots: 0,
        teaching_periods: 0,
        calendar_weeks,
        skipped: Vec::new(),
    };
    match &input.pattern {
        Pattern::Weekly { per_weekday } => {
            if per_weekday.iter().any(|n| *n > MAX_PER_DAY) {
                return Err(CalendarError::InvalidPattern);
            }
            weekly(input, per_weekday, &mut out);
        }
        Pattern::Zjazd { sessions } => {
            if sessions.iter().any(|s| s.hours > MAX_PER_DAY) {
                return Err(CalendarError::InvalidPattern);
            }
            zjazd(input, sessions, &mut out);
        }
    }
    out.teaching_periods = out.periods.len() as u32;
    Ok(out)
}

fn push_slots(out: &mut Schedule, period: &mut Period, date: NaiveDate, count: u8) {
    for _ in 0..count {
        out.total_slots += 1;
        let n = period.slots.len() as u32 + 1;
        period.slots.push(Slot {
            seq: out.total_slots,
            n,
            date,
        });
    }
}

fn weekly(input: &CalendarInput, per_weekday: &[u8; 7], out: &mut Schedule) {
    let mut week_start = monday(input.start);
    while week_start <= input.end {
        let mut p = Period {
            index: out.periods.len() as u32 + 1,
            kind: PeriodKind::Week,
            start: week_start,
            end: week_start + Duration::days(6),
            slots: Vec::new(),
        };
        for offset in 0..7 {
            let date = week_start + Duration::days(offset);
            let count = per_weekday[offset as usize];
            if date < input.start || date > input.end || count == 0 {
                continue;
            }
            match break_kind(date, &input.breaks) {
                Some(kind) => out.skipped.push(Skipped { date, kind }),
                None => push_slots(out, &mut p, date, count),
            }
        }
        if !p.slots.is_empty() {
            out.periods.push(p);
        }
        week_start += Duration::days(7);
    }
}

fn zjazd(input: &CalendarInput, sessions: &[Session], out: &mut Schedule) {
    let mut list: Vec<Session> = sessions
        .iter()
        .copied()
        .filter(|s| s.hours > 0 && s.date >= input.start && s.date <= input.end)
        .collect();
    list.sort_by_key(|s| s.date);
    let mut current: Option<Period> = None;
    for s in list {
        if let Some(kind) = break_kind(s.date, &input.breaks) {
            out.skipped.push(Skipped { date: s.date, kind });
            continue;
        }
        let continues = current
            .as_ref()
            .is_some_and(|p| (s.date - p.end).num_days() <= 1);
        if !continues {
            if let Some(done) = current.take() {
                out.periods.push(done);
            }
            current = Some(Period {
                index: out.periods.len() as u32 + 1,
                kind: PeriodKind::Zjazd,
                start: s.date,
                end: s.date,
                slots: Vec::new(),
            });
        }
        if let Some(p) = current.as_mut() {
            p.end = s.date;
            push_slots(out, p, s.date, s.hours);
        }
    }
    if let Some(done) = current {
        out.periods.push(done);
    }
}

#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;

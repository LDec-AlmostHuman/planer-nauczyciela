//! Pre-filled start/end and breaks for a class, from the school-year data and public holidays.
//! The teacher can edit everything afterwards.

use crate::error::CalendarError;
use crate::holidays::public_holidays;
use crate::model::{Break, BreakKind};
use crate::years;
use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

/// Cohort: classic September start or a February-start (adult/vocational) semester.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cohort {
    /// September start.
    Sep,
    /// February start.
    Feb,
}

/// Request for defaults.
#[derive(Debug, Clone, Deserialize)]
pub struct DefaultsReq {
    /// School year id.
    pub school_year: String,
    /// Voivodeship code (decides the ferie group).
    pub voivodeship: String,
    /// Cohort.
    pub cohort: Cohort,
    /// Graduating class (ends earlier).
    #[serde(default)]
    pub graduating: bool,
    /// School type code (only used for February graduating cohorts).
    #[serde(default)]
    pub school_type: Option<String>,
}

/// Suggested dates and breaks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Defaults {
    /// Suggested first day.
    pub start: NaiveDate,
    /// Suggested last day.
    pub end: NaiveDate,
    /// Breaks inside the range, sorted.
    pub breaks: Vec<Break>,
}

/// Compute defaults for a class.
pub fn defaults_for(req: &DefaultsReq) -> Result<Defaults, CalendarError> {
    let y = years::get(&req.school_year).ok_or(CalendarError::UnknownSchoolYear)?;
    let (start, end) = match (req.cohort, req.graduating) {
        (Cohort::Sep, false) => (y.start, y.end),
        (Cohort::Sep, true) => (y.start, y.graduating_end),
        (Cohort::Feb, false) => (y.feb_start, y.end),
        (Cohort::Feb, true) if req.school_type.as_deref() == Some("lo_dor") => {
            (y.start, y.feb_graduating_end_lo_dor)
        }
        (Cohort::Feb, true) => (y.start, y.feb_graduating_end_other),
    };
    let mut breaks: Vec<Break> = y
        .events
        .iter()
        .filter(|e| {
            e.voivodeships
                .as_ref()
                .is_none_or(|v| v.contains(&req.voivodeship))
        })
        .filter(|e| e.to >= start && e.from <= end)
        .map(|e| Break {
            from: e.from,
            to: e.to,
            kind: e.kind,
            code: None,
            label: None,
        })
        .collect();
    let in_break = |d: NaiveDate, list: &[Break]| list.iter().any(|b| b.contains(d));
    let holidays: Vec<Break> = (start.year()..=end.year())
        .flat_map(public_holidays)
        .filter(|(d, _)| *d >= start && *d <= end && !in_break(*d, &breaks))
        .map(|(d, code)| Break {
            from: d,
            to: d,
            kind: BreakKind::Holiday,
            code: Some(code.to_string()),
            label: None,
        })
        .collect();
    breaks.extend(holidays);
    breaks.sort_by_key(|b| b.from);
    Ok(Defaults { start, end, breaks })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(v: &str, cohort: Cohort, graduating: bool) -> DefaultsReq {
        DefaultsReq {
            school_year: "2026/2027".into(),
            voivodeship: v.into(),
            cohort,
            graduating,
            school_type: None,
        }
    }

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn test_mazowieckie_gets_ferie_group_b_only() {
        let r = defaults_for(&req("mazowieckie", Cohort::Sep, false)).unwrap();
        let ferie: Vec<_> = r
            .breaks
            .iter()
            .filter(|b| b.kind == BreakKind::Ferie)
            .collect();
        assert_eq!(ferie.len(), 1);
        assert_eq!(ferie[0].from, d(2027, 2, 1));
        assert_eq!((r.start, r.end), (d(2026, 9, 1), d(2027, 6, 25)));
    }

    #[test]
    fn test_graduating_class_ends_30_april_without_may_holidays() {
        let r = defaults_for(&req("slaskie", Cohort::Sep, true)).unwrap();
        assert_eq!(r.end, d(2027, 4, 30));
        assert!(r.breaks.iter().all(|b| b.from <= d(2027, 4, 30)));
        assert!(r.breaks.iter().any(|b| b.code.as_deref() == Some("nov11")));
    }

    #[test]
    fn test_christmas_days_are_not_duplicated_as_holidays() {
        let r = defaults_for(&req("slaskie", Cohort::Sep, false)).unwrap();
        assert!(!r.breaks.iter().any(|b| b.code.as_deref() == Some("dec25")));
    }

    #[test]
    fn test_unknown_year_is_rejected() {
        let mut q = req("slaskie", Cohort::Sep, false);
        q.school_year = "1999/2000".into();
        assert_eq!(defaults_for(&q), Err(CalendarError::UnknownSchoolYear));
    }

    #[test]
    fn test_feb_cohort_starts_1_february() {
        let r = defaults_for(&req("lubuskie", Cohort::Feb, false)).unwrap();
        assert_eq!(r.start, d(2027, 2, 1));
    }
}

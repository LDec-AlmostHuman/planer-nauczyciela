//! Embedded school-year data (MEN calendar). One JSON file per school year in `data/`.

use crate::model::BreakKind;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// A dated event of the school year (break, ferie).
#[derive(Debug, Clone, Deserialize)]
pub struct YearEvent {
    /// Kind.
    pub kind: BreakKind,
    /// First day.
    pub from: NaiveDate,
    /// Last day.
    pub to: NaiveDate,
    /// Voivodeships the event applies to (`None` = all).
    #[serde(default)]
    pub voivodeships: Option<Vec<String>>,
}

/// One school year.
#[derive(Debug, Clone, Deserialize)]
pub struct SchoolYear {
    /// Id, e.g. "2026/2027".
    pub id: String,
    /// Source of the data.
    pub source: String,
    /// First day of classes.
    pub start: NaiveDate,
    /// Last day of classes.
    pub end: NaiveDate,
    /// Last day for graduating LO/technikum/branżowa II classes.
    pub graduating_end: NaiveDate,
    /// Start of February cohorts.
    pub feb_start: NaiveDate,
    /// Last day for graduating February-cohort LO dla dorosłych.
    pub feb_graduating_end_lo_dor: NaiveDate,
    /// Last day for other graduating February cohorts.
    pub feb_graduating_end_other: NaiveDate,
    /// Breaks and ferie.
    pub events: Vec<YearEvent>,
}

/// Public summary for `/api/reference`.
#[derive(Debug, Clone, Serialize)]
pub struct SchoolYearInfo {
    /// Id.
    pub id: String,
    /// First day of classes.
    pub start: NaiveDate,
    /// Last day of classes.
    pub end: NaiveDate,
    /// Graduating classes end.
    pub graduating_end: NaiveDate,
    /// February cohort start.
    pub feb_start: NaiveDate,
}

// Phase 24 D (2026-12-11): 2027/2028 for moving a class to the next school year. Its dates follow
// the regulation's rules (MEN's full calendar for it comes out around May 2027 - check it then);
// the ferie are MEN's announcement of 02.04.2026.
const RAW: &[&str] = &[
    include_str!("../data/2026-2027.json"),
    include_str!("../data/2027-2028.json"),
];

/// All embedded school years (parsed once).
pub fn all() -> &'static [SchoolYear] {
    static YEARS: OnceLock<Vec<SchoolYear>> = OnceLock::new();
    YEARS.get_or_init(|| {
        RAW.iter()
            .filter_map(|r| serde_json::from_str(r).ok())
            .collect()
    })
}

/// Find a school year by id.
pub fn get(id: &str) -> Option<&'static SchoolYear> {
    all().iter().find(|y| y.id == id)
}

/// Summaries for the reference endpoint.
pub fn infos() -> Vec<SchoolYearInfo> {
    all()
        .iter()
        .map(|y| SchoolYearInfo {
            id: y.id.clone(),
            start: y.start,
            end: y.end,
            graduating_end: y.graduating_end,
            feb_start: y.feb_start,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_embedded_years_parse() {
        let y = super::get("2026/2027").expect("2026/2027 embedded");
        assert_eq!(y.events.len(), 5);
        assert_eq!(super::all().len(), super::RAW.len());
    }

    /// Phase 24 D: 2027/2028 by the regulation's rules (Dz.U. 2023 poz. 1211) and MEN's ferie.
    #[test]
    fn test_2027_2028_follows_the_regulation() {
        use chrono::{Datelike, NaiveDate, Weekday};
        let y = super::get("2027/2028").expect("2027/2028 embedded");
        let d = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
        assert_eq!(y.start, d("2027-09-01"));
        assert_eq!(y.end, d("2028-06-23"), "the Friday after 20 June");
        assert_eq!(
            y.graduating_end,
            d("2028-04-28"),
            "the last Friday of April"
        );
        assert_eq!(y.feb_start, d("2028-02-01"));
        for day in [y.end, y.graduating_end] {
            assert_eq!(day.weekday(), Weekday::Fri);
        }
        let ferie: Vec<_> = y
            .events
            .iter()
            .filter_map(|e| e.voivodeships.as_ref())
            .collect();
        let mut all: Vec<&String> = ferie.iter().flat_map(|v| v.iter()).collect();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), 16, "every voivodeship has its ferie once");
    }
}

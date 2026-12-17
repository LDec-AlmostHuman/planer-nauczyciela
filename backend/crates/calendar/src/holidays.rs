//! Polish public holidays (ustawa o dniach wolnych od pracy), incl. Wigilia since 2025.

use chrono::{Duration, NaiveDate};

/// Easter Sunday (Anonymous Gregorian algorithm).
pub fn easter(year: i32) -> NaiveDate {
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = (h + l - 7 * m + 114) % 31 + 1;
    // The algorithm always yields a valid March/April date.
    NaiveDate::from_ymd_opt(year, month as u32, day as u32).unwrap_or_default()
}

/// Public holidays of a calendar year as (date, code).
pub fn public_holidays(year: i32) -> Vec<(NaiveDate, &'static str)> {
    let fixed = |m: u32, d: u32| NaiveDate::from_ymd_opt(year, m, d).unwrap_or_default();
    let e = easter(year);
    let mut v = vec![
        (fixed(1, 1), "jan1"),
        (fixed(1, 6), "jan6"),
        (e, "easter_sun"),
        (e + Duration::days(1), "easter_mon"),
        (fixed(5, 1), "may1"),
        (fixed(5, 3), "may3"),
        (e + Duration::days(49), "pentecost"),
        (e + Duration::days(60), "corpus_christi"),
        (fixed(8, 15), "aug15"),
        (fixed(11, 1), "nov1"),
        (fixed(11, 11), "nov11"),
        (fixed(12, 25), "dec25"),
        (fixed(12, 26), "dec26"),
    ];
    if year >= 2025 {
        v.push((fixed(12, 24), "dec24"));
    }
    v.sort();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn test_easter_known_dates() {
        assert_eq!(easter(2024), d(2024, 3, 31));
        assert_eq!(easter(2025), d(2025, 4, 20));
        assert_eq!(easter(2026), d(2026, 4, 5));
        assert_eq!(easter(2027), d(2027, 3, 28));
    }

    #[test]
    fn test_movable_feasts_2027() {
        let h = public_holidays(2027);
        assert!(h.contains(&(d(2027, 3, 29), "easter_mon")));
        assert!(h.contains(&(d(2027, 5, 16), "pentecost")));
        assert!(h.contains(&(d(2027, 5, 27), "corpus_christi")));
    }

    #[test]
    fn test_wigilia_only_from_2025() {
        assert!(public_holidays(2025).iter().any(|(_, c)| *c == "dec24"));
        assert!(!public_holidays(2024).iter().any(|(_, c)| *c == "dec24"));
    }
}

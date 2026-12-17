use super::*;
use crate::LicenceKind;
use chrono::Utc;
use uuid::Uuid;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn lic(kind: LicenceKind, from: NaiveDate, to: NaiveDate) -> LicencePayload {
    LicencePayload {
        v: 1,
        licence_id: Uuid::new_v4(),
        key_id: "k1".into(),
        school_id: Uuid::nil(),
        school_name: "Szkoła".into(),
        kind,
        valid_from: from,
        valid_to: to,
        max_teachers: 0,
        holder: crate::LicenceHolder::School,
        issued_at: Utc::now(),
    }
}

fn year() -> LicencePayload {
    lic(LicenceKind::SchoolYear, d(2026, 9, 1), d(2027, 6, 25))
}

#[test]
fn test_no_licences_is_not_installed() {
    assert_eq!(
        compute_status(&[], d(2026, 10, 1)).state,
        AccessState::NotInstalled
    );
}

#[test]
fn test_mid_year_is_active() {
    let s = compute_status(&[year()], d(2026, 10, 1));
    assert_eq!(s.state, AccessState::Active);
    assert_eq!(s.covered_until, Some(d(2027, 6, 25)));
}

#[test]
fn test_warning_starts_14_days_before_end() {
    assert_eq!(
        compute_status(&[year()], d(2027, 6, 10)).state,
        AccessState::Active
    );
    assert_eq!(
        compute_status(&[year()], d(2027, 6, 11)).state,
        AccessState::Warning
    );
}

#[test]
fn test_final_warning_starts_3_days_before_end() {
    assert_eq!(
        compute_status(&[year()], d(2027, 6, 21)).state,
        AccessState::Warning
    );
    assert_eq!(
        compute_status(&[year()], d(2027, 6, 22)).state,
        AccessState::FinalWarning
    );
    let last = compute_status(&[year()], d(2027, 6, 25));
    assert_eq!(last.state, AccessState::FinalWarning);
    assert_eq!(last.days_left, Some(0));
}

#[test]
fn test_locked_the_day_after_last_day() {
    let s = compute_status(&[year()], d(2027, 6, 26));
    assert_eq!(s.state, AccessState::Locked);
    assert!(!s.has_access());
}

#[test]
fn test_summer_extension_removes_june_warning() {
    let summer = lic(LicenceKind::Summer, d(2027, 6, 26), d(2027, 8, 31));
    let s = compute_status(&[year(), summer], d(2027, 6, 20));
    assert_eq!(s.state, AccessState::Active);
    assert_eq!(s.covered_until, Some(d(2027, 8, 31)));
}

#[test]
fn test_next_year_code_entered_in_advance_chains_coverage() {
    let summer = lic(LicenceKind::Summer, d(2027, 6, 26), d(2027, 8, 31));
    let next = lic(LicenceKind::SchoolYear, d(2027, 9, 1), d(2028, 6, 23));
    let s = compute_status(&[next, year(), summer], d(2027, 6, 20));
    assert_eq!(s.covered_until, Some(d(2028, 6, 23)));
}

#[test]
fn test_gap_between_licences_breaks_chain() {
    let next = lic(LicenceKind::SchoolYear, d(2027, 9, 1), d(2028, 6, 23));
    let s = compute_status(&[year(), next.clone()], d(2027, 6, 20));
    assert_eq!(s.covered_until, Some(d(2027, 6, 25)));
    let locked = compute_status(&[year(), next], d(2027, 7, 10));
    assert_eq!(locked.state, AccessState::Locked);
    assert_eq!(locked.next_starts, Some(d(2027, 9, 1)));
}

/// Phase 24 E: the holder is the covering licence's, else the newest one's; none is a school.
#[test]
fn test_the_holder_of_a_schools_licences() {
    use crate::LicenceHolder::{School, Teacher};
    assert_eq!(holder_of(&[], d(2026, 10, 1)), School);
    let mut teacher = year();
    teacher.holder = Teacher;
    assert_eq!(holder_of(&[teacher.clone()], d(2026, 10, 1)), Teacher);
    assert_eq!(
        holder_of(&[teacher.clone()], d(2027, 8, 1)),
        Teacher,
        "locked keeps its kind"
    );
    let summer = lic(LicenceKind::Summer, d(2027, 6, 26), d(2027, 8, 31));
    assert_eq!(
        holder_of(&[teacher, summer], d(2027, 7, 1)),
        School,
        "the covering one"
    );
}

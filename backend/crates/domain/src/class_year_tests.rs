use super::*;
use calendar::defaults::Cohort;
use calendar::{Break, BreakKind, Session};
use chrono::NaiveDate;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn class(pattern: Pattern) -> ClassInput {
    ClassInput {
        name: "2HR".into(),
        subject: "reklama".into(),
        subject_name: Some("Kampanie reklamowe".into()),
        school_type: "technikum".into(),
        study_form: "dzienna".into(),
        grade: 2,
        profile: Some("technik reklamy".into()),
        qualification: Some("pgf08".into()),
        voivodeship: "mazowieckie".into(),
        school_year: "2026/2027".into(),
        cohort: Cohort::Sep,
        graduating: false,
        curriculum_version: Some("2024".into()),
        calendar: CalendarInput {
            start: d(2026, 9, 1),
            end: d(2027, 6, 25),
            pattern,
            breaks: vec![Break {
                from: d(2026, 11, 2),
                to: d(2026, 11, 2),
                kind: BreakKind::Dyrektor,
                code: None,
                label: Some("dzień dyrektorski".into()),
            }],
        },
        school_name: Some("Zespół Szkół nr 1".into()),
        variant: Some("iii2".into()),
    }
}

#[test]
fn test_the_next_school_year() {
    assert_eq!(next_school_year("2026/2027").as_deref(), Some("2027/2028"));
    assert_eq!(next_school_year("2099/2100").as_deref(), Some("2100/2101"));
    assert_eq!(next_school_year("2026"), None);
    assert_eq!(next_school_year("2026/2028"), None);
}

#[test]
fn test_the_class_keeps_its_data_with_the_new_years_calendar() {
    let old = class(Pattern::Weekly {
        per_weekday: [2, 0, 1, 0, 0, 0, 0],
    });
    let new = next_year_input(&old).unwrap();
    assert_eq!(new.school_year, "2027/2028");
    assert_eq!(
        (new.name.as_str(), new.grade),
        ("2HR", 2),
        "new pupils, same class"
    );
    assert_eq!(new.qualification, old.qualification);
    assert_eq!(new.subject_name, old.subject_name);
    assert_eq!(
        new.school_name, old.school_name,
        "Phase 24 E: the class's school stays"
    );
    assert_eq!(
        new.variant, old.variant,
        "Phase 25 stage 3b: the podstawa's variant stays"
    );
    assert_eq!(
        new.calendar.pattern, old.calendar.pattern,
        "the timetable stays"
    );
    assert_eq!(
        (new.calendar.start, new.calendar.end),
        (d(2027, 9, 1), d(2028, 6, 23))
    );
    // Mazowieckie: ferie 31.01-13.02.2028; the old year's dyrektor day is not carried over.
    assert!(
        new.calendar
            .breaks
            .iter()
            .any(|b| b.kind == BreakKind::Ferie && b.from == d(2028, 1, 31))
    );
    assert!(new.calendar.breaks.iter().all(|b| b.from >= d(2027, 9, 1)));
    assert!(
        !new.calendar
            .breaks
            .iter()
            .any(|b| b.kind == BreakKind::Dyrektor)
    );
    assert!(calendar::compute(&new.calendar).unwrap().total_slots > 0);
}

#[test]
fn test_a_graduating_class_ends_in_april_and_a_zjazd_loses_its_dates() {
    let mut old = class(Pattern::Zjazd {
        sessions: vec![Session {
            date: d(2026, 9, 12),
            hours: 6,
        }],
    });
    old.graduating = true;
    let new = next_year_input(&old).unwrap();
    assert_eq!(new.calendar.end, d(2028, 4, 28));
    assert_eq!(
        new.calendar.pattern,
        Pattern::Zjazd {
            sessions: Vec::new()
        }
    );
    // A zjazd class without its new dates is still a valid class (a plan without dates).
    assert_eq!(calendar::compute(&new.calendar).unwrap().total_slots, 0);
}

#[test]
fn test_a_year_planer_has_no_calendar_for_is_refused() {
    let mut old = class(Pattern::Weekly {
        per_weekday: [1, 0, 0, 0, 0, 0, 0],
    });
    old.school_year = "2027/2028".into();
    assert!(matches!(
        next_year_input(&old),
        Err(CalendarError::UnknownSchoolYear)
    ));
}

#[test]
fn test_the_profile_forgets_the_old_pupils() {
    let old = ClassProfile {
        students_count: Some(28),
        lesson_minutes: Some(45),
        equipment: vec!["projector".into()],
        needs_note: Some("3 osoby potrzebują krótszych poleceń".into()),
        profile_kind: Some("mundurowy".into()),
        extended: true,
        homework: true,
    };
    let new = next_year_profile(&old);
    assert_eq!(
        (new.students_count, new.needs_note.as_deref()),
        (None, None)
    );
    assert_eq!(new.lesson_minutes, Some(45));
    assert_eq!(new.equipment, old.equipment);
    assert_eq!(new.profile_kind.as_deref(), Some("mundurowy"));
    assert!(new.extended && new.homework);
}

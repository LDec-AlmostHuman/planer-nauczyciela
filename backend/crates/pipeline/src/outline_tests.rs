use super::*;
use chrono::NaiveDate;

pub(crate) fn ctx(total: u32) -> ClassContext {
    ClassContext {
        subject: "marketing_reklama".into(),
        subject_name: None,
        school_type: "technikum".into(),
        study_form: "dzienna".into(),
        grade: 4,
        qualification: Some("pgf08".into()),
        profile: None,
        school_year: "2026/2027".into(),
        graduating: true,
        first_date: NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(),
        last_date: NaiveDate::from_ymd_opt(2027, 4, 30).unwrap(),
        slot_periods: (0..total).map(|i| i / 4 + 1).collect(),
        period_kind: "week".into(),
        profile_kind: None,
        extended: false,
        homework: false,
        podstawa: vec![],
        podstawa_sections: vec![],
        podstawa_readings: vec![],
        podstawa_this_year: false,
    }
}

#[test]
fn test_rescale_hits_total_and_keeps_minimum_one() {
    for (counts, total) in [
        (vec![10, 10, 10], 121u32),
        (vec![1, 1, 50], 30),
        (vec![5; 20], 7),
        (vec![3, 9], 12),
    ] {
        let r = rescale(&counts, total);
        assert_eq!(
            r.iter().sum::<u32>(),
            total.min(r.len() as u32).max(total),
            "{counts:?} -> {r:?}"
        );
        assert!(r.iter().all(|c| *c >= 1));
    }
}

#[test]
fn test_rescale_exact_input_is_unchanged() {
    assert_eq!(rescale(&[3, 9], 12), vec![3, 9]);
}

#[test]
fn test_more_units_than_lessons_keeps_first_units() {
    assert_eq!(rescale(&[5; 20], 7), vec![1; 7]);
}

#[test]
fn test_assign_ranges_are_consecutive_with_periods() {
    let mut units: Vec<Unit> = [5u32, 3, 4]
        .iter()
        .map(|l| Unit {
            index: 0,
            title: "x".into(),
            lessons: *l,
            goals: vec![],
            milestone: None,
            from_seq: 0,
            to_seq: 0,
            from_period: 0,
            to_period: 0,
        })
        .collect();
    assign_ranges(&mut units, &ctx(12));
    assert_eq!(
        (units[0].from_seq, units[0].to_seq, units[0].to_period),
        (1, 5, 2)
    );
    assert_eq!(
        (
            units[2].index,
            units[2].from_seq,
            units[2].to_seq,
            units[2].to_period
        ),
        (3, 9, 12, 3)
    );
}

#[tokio::test]
async fn test_mock_outline_matches_client_example_total() {
    let task = OutlineTask {
        context: ctx(121),
        prompt: "Przygotuj do egzaminu PGF.08".into(),
    };
    let r = run_outline(&Provider::Mock, &task).await.unwrap();
    assert_eq!(r.outline.units.iter().map(|u| u.lessons).sum::<u32>(), 121);
    assert_eq!(r.outline.units.last().unwrap().to_seq, 121);
}

#[test]
fn test_prompts_list_the_podstawa_and_require_its_codes() {
    use domain::plan::curriculum::OfficialRequirement;
    let mut c = ctx(12);
    let plain = crate::prompts::outline_user(&c, "Plan");
    assert!(!plain.contains("Podstawa programowa (wersja"));
    c.podstawa = vec![OfficialRequirement {
        code: "PGF.08.3.6".into(),
        text: "opracowuje plan kampanii reklamowej".into(),
        optional: None,
    }];
    let outline = crate::prompts::outline_user(&c, "Plan");
    assert!(outline.contains("PGF.08.3.6: opracowuje plan kampanii reklamowej"));
    assert!(outline.contains("objąć wszystkie wymagania"));
    let unit = Unit {
        index: 1,
        title: "Planowanie kampanii".into(),
        lessons: 12,
        goals: vec![],
        milestone: None,
        from_seq: 1,
        to_seq: 12,
        from_period: 1,
        to_period: 3,
    };
    let o = Outline {
        summary: "S".into(),
        units: vec![unit],
    };
    let whole = crate::lessons_run::Part {
        first: 1,
        count: 12,
        earlier: vec![],
    };
    let lessons = crate::prompts::lessons_user(&c, "Plan", &o, &o.units[0], &whole);
    // 2026-11-10: the lessons are written first (timed steps); the requirements are matched to the
    // whole unit afterwards, so the lessons prompt carries no podstawa list.
    assert!(!lessons.contains("PGF.08.3.6:"), "{lessons}");
    assert!(lessons.contains("w polu steps"), "{lessons}");
}

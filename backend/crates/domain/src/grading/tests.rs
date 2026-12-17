use super::entry::{AssessmentInput, EntryInput, compute};
use super::summary::{Graded, student};
use super::*;
use uuid::Uuid;

fn scale(rounding: &str) -> Scale {
    Scale {
        rounding: rounding.into(),
        ..templates()[0].clone()
    }
}

fn assessment(kind: &str, area: &str, weight: i32) -> AssessmentInput {
    AssessmentInput {
        title: "T".into(),
        date: chrono::NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(),
        category: "kartkowka".into(),
        area: area.into(),
        kind: kind.into(),
        max_points: Some(10.0),
        levels: vec!["opisuje".into(), "wyjaśnia".into(), "uzasadnia".into()],
        weight,
    }
}

fn entry(id: Uuid, state: &str, points: Option<f64>) -> EntryInput {
    EntryInput {
        student_id: id,
        state: state.into(),
        points,
        level: None,
        grade: None,
        comment: None,
    }
}

#[test]
fn test_continuous_thresholds_and_rounding() {
    let none = scale("none");
    assert_eq!(none.grade_for(29.99).unwrap().label, "niedostateczny");
    assert_eq!(none.grade_for(30.0).unwrap().label, "dopuszczający");
    assert_eq!(
        none.grade_for(44.7).unwrap().label,
        "dopuszczający",
        "no gap between thresholds"
    );
    assert_eq!(none.grade_for(100.0).unwrap().label, "celujący");
    assert_eq!(
        none.grade_for(0.0).unwrap().label,
        "niedostateczny",
        "0% exists"
    );
    assert_eq!(
        scale("integer").grade_for(29.5).unwrap().label,
        "dopuszczający",
        "rounded first"
    );
    assert_eq!(
        scale("one_decimal").grade_for(29.94).unwrap().label,
        "niedostateczny"
    );
}

#[test]
fn test_scale_validation() {
    assert!(templates().iter().all(Scale::valid));
    let mut s = scale("none");
    s.thresholds[0].from = 5.0;
    assert!(!s.valid(), "must start at 0");
    let mut s = scale("none");
    s.thresholds.swap(1, 2);
    assert!(!s.valid(), "must increase");
    assert!(
        !Scale {
            rounding: "half".into(),
            ..scale("none")
        }
        .valid()
    );
}

#[test]
fn test_missing_data_is_never_a_number() {
    let a = assessment("points", "knowledge", 1);
    let id = Uuid::new_v4();
    assert!(entry(id, "absent", None).valid(&a, None));
    assert!(
        !entry(id, "absent", Some(0.0)).valid(&a, None),
        "absent cannot carry points"
    );
    assert!(!entry(id, "value", Some(11.0)).valid(&a, None));
    let c = compute(&a, &entry(id, "absent", None), Some(&scale("none")));
    assert_eq!((c.percent, c.value), (None, None));
    let c = compute(&a, &entry(id, "value", Some(0.0)), Some(&scale("none")));
    assert_eq!(
        (c.percent, c.result.as_deref()),
        (Some(0.0), Some("niedostateczny"))
    );
}

#[test]
fn test_summary_weights_knowledge_and_keeps_participation_apart() {
    let s = scale("integer");
    let id = Uuid::new_v4();
    let (k1, k2, k3, p) = (
        assessment("points", "knowledge", 2),
        assessment("points", "knowledge", 1),
        assessment("points", "knowledge", 1),
        assessment("criterion", "participation", 1),
    );
    let e1 = [entry(id, "value", Some(10.0))];
    let e2 = [entry(id, "value", Some(5.0))];
    let e3 = [entry(id, "absent", None)];
    let ep = [EntryInput {
        level: Some(2),
        ..entry(id, "value", None)
    }];
    let all = [
        Graded {
            id: Uuid::new_v4(),
            input: &k1,
            entries: &e1,
        },
        Graded {
            id: Uuid::new_v4(),
            input: &k2,
            entries: &e2,
        },
        Graded {
            id: Uuid::new_v4(),
            input: &k3,
            entries: &e3,
        },
        Graded {
            id: Uuid::new_v4(),
            input: &p,
            entries: &ep,
        },
    ];
    let sum = student(id, "Uczeń", &all, Some(&s));
    // 100% -> 6 (weight 2), 50% -> 3 (weight 1): (12 + 3) / 3 = 5.0; the absence is not a number.
    assert_eq!(
        (
            sum.knowledge.average,
            sum.knowledge.graded,
            sum.knowledge.missing
        ),
        (Some(5.0), 2, 1)
    );
    assert_eq!(
        (
            sum.participation.len(),
            sum.participation[0].result.as_deref()
        ),
        (1, Some("wyjaśnia"))
    );
}

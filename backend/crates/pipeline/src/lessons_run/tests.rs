use super::*;
use domain::generation::{ClassContext, Outline};

fn unit(lessons: u32) -> Unit {
    Unit {
        index: 2,
        title: "Badania".into(),
        lessons,
        goals: vec![],
        milestone: Some(domain::generation::Milestone {
            kind: "test".into(),
            title: "Zaliczenie".into(),
        }),
        from_seq: 14,
        to_seq: 13 + lessons,
        from_period: 5,
        to_period: 9,
    }
}

#[test]
fn test_parts_are_balanced_and_cover_all_lessons() {
    assert_eq!(parts(13, 6), [(1, 5), (6, 4), (10, 4)]);
    assert_eq!(parts(6, 6), [(1, 6)]);
    assert_eq!(parts(7, 6), [(1, 4), (5, 3)]);
    assert_eq!(parts(1, 6), [(1, 1)]);
}

#[test]
fn test_task_line_for_a_part_lists_the_lessons_already_written() {
    let u = unit(13);
    let whole = task_line(
        &unit(5),
        &Part {
            first: 1,
            count: 5,
            earlier: vec![],
        },
    );
    assert!(whole.starts_with("Rozpisz dział 2 \"Badania\" na dokładnie 5 lekcji"));
    let p = Part {
        first: 6,
        count: 4,
        earlier: vec!["Ankieta".into(), "Wywiad".into()],
    };
    let line = task_line(&u, &p);
    assert!(
        line.contains("tylko lekcje 6-9 tego działu: dokładnie 4 lekcji"),
        "{line}"
    );
    assert!(
        line.contains("(lekcje nr 19-22 w roku)") && line.contains("Ankieta; Wywiad"),
        "{line}"
    );
    assert!(!ends_unit(&u, &p));
    assert!(ends_unit(
        &u,
        &Part {
            first: 10,
            count: 4,
            earlier: vec![]
        }
    ));
}

#[tokio::test]
async fn test_a_unit_of_thirteen_is_written_in_three_parts_with_topics_kept() {
    let u = unit(13);
    let mut topics: Vec<String> = (1..=13).map(|i| format!("Temat {i}")).collect();
    // Phase 22 (C3): topic 5 has two hours; its second hour opens the second part.
    topics[5] = topics[4].clone();
    let mut conts = vec![false; 13];
    conts[5] = true;
    let task = LessonsTask {
        context: ClassContext {
            subject: "marketing_reklama".into(),
            subject_name: None,
            school_type: "technikum".into(),
            study_form: "dzienna".into(),
            grade: 2,
            qualification: Some("pgf08".into()),
            profile: None,
            school_year: "2026/2027".into(),
            graduating: false,
            first_date: chrono::NaiveDate::from_ymd_opt(2026, 9, 2).unwrap(),
            last_date: chrono::NaiveDate::from_ymd_opt(2027, 6, 23).unwrap(),
            slot_periods: (1..=40).collect(),
            period_kind: "week".into(),
            profile_kind: None,
            extended: false,
            homework: false,
            podstawa: vec![],
            podstawa_sections: vec![],
            podstawa_readings: vec![],
            podstawa_this_year: false,
        },
        prompt: "Plan".into(),
        outline: Outline {
            summary: "S".into(),
            units: vec![u],
        },
        unit_index: 2,
        topics: topics.clone(),
        conts,
    };
    let p = llm::progress::Progress::new();
    let r = llm::progress::scope(p.clone(), run_lessons(&llm::Provider::Mock, &task))
        .await
        .unwrap();
    assert_eq!(r.lessons.len(), 13);
    let got: Vec<String> = r.lessons.iter().map(|l| l.topic.clone()).collect();
    assert_eq!(got, topics);
    let cont: Vec<bool> = r.lessons.iter().map(|l| l.continues).collect();
    assert_eq!(cont.iter().filter(|c| **c).count(), 1);
    assert!(cont[5]);
    let s = llm::progress::snapshot(&p);
    assert_eq!((s.items_total, s.phase), (13, "reading"));
}

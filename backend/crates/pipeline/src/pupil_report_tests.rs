//! The facts of a pupil's summary: sums done here, nothing that says who the pupil is, and only
//! the changes that fit the profile offered.

use super::*;
use chrono::NaiveDate;
use domain::adapt::report::ReportCheck;
use domain::adapt::version::VersionNeeds;

fn task(lessons: usize) -> ReportTask {
    let part = |part: &str, seconds, opens| ReportPart {
        part: part.into(),
        seconds,
        opens,
    };
    let one = |i: u32| ReportLesson {
        topic: format!("Temat {i}"),
        day: NaiveDate::from_ymd_opt(2026, 12, i).unwrap(),
        parts: vec![part("note", 40, 1), part("worksheet", 300, 2)],
        check: Some(ReportCheck {
            tries: 2,
            first_right: Some(i.is_multiple_of(2)),
            right: true,
            ticked: 3,
            items: 5,
        }),
        own: i == 1,
    };
    ReportTask {
        subject: "Język polski".into(),
        class: "liceum ogólnokształcące, klasa 4".into(),
        pupil: VersionNeeds {
            needs: vec!["shorter_texts".into()],
            note: "lubi sport".into(),
            choices: None,
        },
        lessons: (1..=lessons as u32).map(one).collect(),
        works: vec![ReportWork {
            title: "Sprawdzian - Inwokacja".into(),
            state: "returned".into(),
            points: Some(9),
            max: 10,
            mark: Some("bdb".into()),
            feedback: Some("Dobrze dobierasz cytaty.".into()),
        }],
    }
}

#[test]
fn test_the_facts_are_added_up_and_the_latest_lessons_named() {
    let f = facts(&task(20));
    for s in [
        "Zalecenia zaznaczone przez nauczyciela: krótsze teksty.",
        "- lekcji: 20, razem 113 min",
        "- pytania sprawdzające: 20, dobrze za pierwszym razem: 10",
        "Ostatnie lekcje (od najstarszej):\n- 06.12 „Temat 6”",
        "poniżej minuty (otwarcia: 1)",
        "„Sprawdzian - Inwokacja”: oddana, 9 z 10 pkt, ocena bdb. Ocena opisowa: Dobrze",
    ] {
        assert!(f.contains(s), "{s}\n{f}");
    }
    assert!(!f.contains("„Temat 5”"), "only the latest ones");
    // The longest part stands first in the sums.
    assert!(
        f.find(": 100 min").unwrap() < f.find(": 13 min").unwrap(),
        "{f}"
    );
    let c = changes(&task(1));
    assert!(
        c.contains("usunąć (remove) można: shorter_texts (krótsze teksty)"),
        "{c}"
    );
    assert!(!c.split("usunąć").next().unwrap().contains("shorter_texts"));
}

#[tokio::test]
async fn test_the_mock_summary_passes_and_a_made_up_number_does_not() {
    let t = task(3);
    let r = run_report(&Provider::Mock, &t).await.unwrap().draft;
    assert!(r.summary.contains("Karta pracy"), "{}", r.summary);
    assert!(
        r.suggestions
            .iter()
            .all(|s| s.need != "shorter_texts" || s.change == "remove")
    );
    let text = |summary: &str| json!({ "summary": summary, "suggestions": [] }).to_string();
    let p = Provider::Pasted(text("Uczeń pracuje 777 minut. To dużo."));
    assert!(run_report(&p, &t).await.is_err());
    let p = Provider::Pasted(text("Uczeń ma 9 z 10 punktów. Dobrze dobiera cytaty."));
    assert!(run_report(&p, &t).await.is_ok());
}

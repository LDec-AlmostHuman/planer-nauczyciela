use super::*;
use serde_json::json;

fn task(n: u16, kind: &str, points: u16, options: &[&str]) -> Task {
    Task {
        n,
        kind: kind.into(),
        text: format!("Zadanie {n}"),
        options: options.iter().map(|o| o.to_string()).collect(),
        points,
        steps: vec![],
        hints: vec![],
    }
}

#[test]
fn test_items_write_out_choices_and_leave_out_examples() {
    let tasks = [
        task(1, "example", 0, &[]),
        task(2, "choice", 1, &["Mickiewicz", "Słowacki"]),
        task(3, "open", 3, &[]),
    ];
    let key = [
        KeyItem {
            n: 2,
            answer: "a".into(),
            correct: Some(0),
        },
        KeyItem {
            n: 3,
            answer: "Do Litwy.".into(),
            correct: None,
        },
    ];
    let answers = json!({ "2": 1, "3": "  Do Litwy, z tęsknoty. " });
    let checked = [
        Checked {
            n: 2,
            right: Some(false),
            points: 0,
        },
        Checked {
            n: 3,
            right: None,
            points: 0,
        },
    ];
    let got = items(&tasks, &key, answers.as_object().unwrap(), &checked);
    assert_eq!(got.len(), 2);
    assert_eq!(
        (got[0].key.as_str(), got[0].answer.as_str(), got[0].right),
        ("a) Mickiewicz", "b) Słowacki", Some(false))
    );
    assert_eq!(
        (got[1].key.as_str(), got[1].answer.as_str(), got[1].right),
        ("Do Litwy.", "Do Litwy, z tęsknoty.", None)
    );
}

#[test]
fn test_fit_keeps_the_check_clamps_points_and_zeroes_blank_answers() {
    let tasks = [
        task(1, "choice", 1, &["x", "y"]),
        task(2, "open", 3, &[]),
        task(3, "open", 2, &[]),
    ];
    let key = [KeyItem {
        n: 1,
        answer: "a".into(),
        correct: Some(0),
    }];
    let answers = json!({ "1": 0, "2": "Odpowiedź" });
    let checked = [
        Checked {
            n: 1,
            right: Some(true),
            points: 1,
        },
        Checked {
            n: 2,
            right: None,
            points: 0,
        },
    ];
    let list = items(&tasks, &key, answers.as_object().unwrap(), &checked);
    let draft = GradeDraft {
        feedback: " Dobra praca. ".into(),
        tasks: vec![
            TaskGrade {
                n: 1,
                points: 0,
                note: "Dobrze.".into(),
            },
            TaskGrade {
                n: 2,
                points: 9,
                note: " Rozwiń. ".into(),
            },
            TaskGrade {
                n: 3,
                points: 2,
                note: String::new(),
            },
            TaskGrade {
                n: 7,
                points: 5,
                note: "obce".into(),
            },
        ],
    };
    let fitted = fit(draft, &list, &checked);
    assert_eq!(fitted.feedback, "Dobra praca.");
    let got: Vec<(u16, u16, &str)> = fitted
        .tasks
        .iter()
        .map(|t| (t.n, t.points, t.note.as_str()))
        .collect();
    assert_eq!(got, [(1, 1, "Dobrze."), (2, 3, "Rozwiń."), (3, 0, "")]);
    let scale = [
        GradeStep {
            grade: "bardzo dobry (5)".into(),
            from_percent: 66,
        },
        GradeStep {
            grade: "dopuszczający (2)".into(),
            from_percent: 40,
        },
    ];
    assert_eq!(
        total(&fitted, 6, &scale),
        (4, Some("bardzo dobry (5)".into()))
    );
    assert_eq!(total(&fitted, 6, &[]), (4, None));
}

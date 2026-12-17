use super::*;
use crate::studio::{QuizQuestion, WorksheetTask};
use serde_json::json;

fn opts(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn test_the_right_option_from_the_key() {
    let o = opts(&["Mickiewicz", "Słowacki", "Krasiński"]);
    assert_eq!(correct_option(&o, "b) Słowacki"), Some(1));
    assert_eq!(correct_option(&o, "B"), Some(1));
    assert_eq!(correct_option(&o, "c."), Some(2));
    assert_eq!(correct_option(&o, "Odpowiedź: Krasiński"), Some(2));
    assert_eq!(correct_option(&o, "nikt"), None);
    assert_eq!(correct_option(&o, "e)"), None);
    // "a" alone is the letter, not the start of a word.
    assert_eq!(correct_option(&opts(&["tak", "nie"]), "a"), Some(0));
    // One option inside another: the longest that the key contains.
    let o = opts(&["kot", "kotlet"]);
    assert_eq!(correct_option(&o, "kotlet"), Some(1));
    assert_eq!(correct_option(&opts(&["ab", "ba"]), "abba"), None);
}

fn sheet_task(kind: &str, part: &str, points: u8) -> WorksheetTask {
    WorksheetTask {
        kind: kind.into(),
        instruction: format!("{kind} {part}"),
        steps: vec!["krok".into()],
        hints: vec!["podpowiedź".into()],
        answer: "odp".into(),
        lines: 3,
        part: part.into(),
        minutes: 5,
        points,
    }
}

#[test]
fn test_a_worksheet_whole_or_only_part_c() {
    let w = Worksheet {
        title: "Karta".into(),
        tasks: vec![
            sheet_task("worked", "A", 2),
            sheet_task("guided", "B", 3),
            sheet_task("independent", "C", 4),
        ],
    };
    let b = from_worksheet(&w, false);
    let t = &b.variants[0].tasks;
    assert_eq!(
        t.iter().map(|t| t.kind.as_str()).collect::<Vec<_>>(),
        ["example", "open", "open"]
    );
    assert_eq!(t.iter().map(|t| t.points).collect::<Vec<_>>(), [0, 3, 4]);
    assert_eq!(max_points(t), 7);
    assert_eq!(b.key[0].items[2].answer, "odp");
    assert!(validate(&b).is_ok());
    let c = from_worksheet(&w, true);
    assert_eq!(c.variants[0].tasks.len(), 1);
    assert_eq!(
        (
            c.variants[0].tasks[0].n,
            c.variants[0].tasks[0].text.as_str()
        ),
        (1, "independent C")
    );
    let none = from_worksheet(
        &Worksheet {
            title: "K".into(),
            tasks: vec![sheet_task("guided", "A", 1)],
        },
        true,
    );
    assert_eq!(validate(&none), Err("homework_empty"));
}

fn q(kind: &str, options: &[&str], answer: &str, points: u8) -> QuizQuestion {
    QuizQuestion {
        text: format!("Pytanie {kind}"),
        kind: kind.into(),
        options: opts(options),
        points,
        answer: answer.into(),
    }
}

#[test]
fn test_a_test_keeps_its_groups_scale_and_minutes() {
    let t = Test {
        title: "Sprawdzian".into(),
        minutes: 45,
        variants: vec![
            QuizVariant {
                name: "A".into(),
                questions: vec![
                    q("choice", &["tak", "nie"], "b) nie", 1),
                    q("calc", &[], "12,5", 2),
                    q("odd", &[], "x", 1),
                ],
            },
            QuizVariant {
                name: "B".into(),
                questions: vec![q("choice", &["tak", "nie"], "?", 1)],
            },
        ],
        scale: vec![
            GradeStep {
                grade: "bardzo dobry (5)".into(),
                from_percent: 90,
            },
            GradeStep {
                grade: "dobry (4)".into(),
                from_percent: 75,
            },
            GradeStep {
                grade: "niedostateczny (1)".into(),
                from_percent: 0,
            },
        ],
    };
    let b = from_test(&t);
    assert_eq!(
        (b.minutes, b.scale.len(), b.variants.len()),
        (Some(45), 3, 2)
    );
    assert_eq!(b.key[0].items[0].correct, Some(1));
    assert_eq!(
        b.key[1].items[0].correct, None,
        "an unclear key is left to the teacher"
    );
    assert_eq!(
        b.variants[0].tasks[2].kind, "open",
        "unknown kinds become open"
    );
    assert!(b.variants[0].tasks[1].options.is_empty());
    assert!(validate(&b).is_ok());
    let quiz = from_quiz(&Quiz {
        title: "K".into(),
        minutes: 0,
        variants: t.variants.clone(),
        grading: String::new(),
    });
    assert_eq!((quiz.minutes, quiz.scale.len()), (None, 0));

    // The automatic check.
    let tasks = &b.variants[0].tasks;
    let key = &b.key[0].items;
    let got = check(
        tasks,
        key,
        json!({ "1": 1, "2": " 12.5 ", "3": "coś" })
            .as_object()
            .unwrap(),
    );
    assert_eq!(
        got.iter().map(|c| (c.right, c.points)).collect::<Vec<_>>(),
        [(Some(true), 1), (Some(true), 2), (None, 0)]
    );
    let got = check(
        tasks,
        key,
        json!({ "1": 0, "2": "12" }).as_object().unwrap(),
    );
    assert_eq!(
        got.iter().map(|c| c.right).collect::<Vec<_>>(),
        [Some(false), Some(false), None]
    );
    let got = check(tasks, key, &Map::new());
    assert_eq!(
        got.iter().map(|c| c.right).collect::<Vec<_>>(),
        [Some(false), Some(false), None]
    );
    assert_eq!(grade_for(&b.scale, 3, 4).as_deref(), Some("dobry (4)"));
    assert_eq!(
        grade_for(&b.scale, 4, 4).as_deref(),
        Some("bardzo dobry (5)")
    );
    assert_eq!(
        grade_for(&b.scale, 0, 4).as_deref(),
        Some("niedostateczny (1)")
    );
    assert_eq!(grade_for(&[], 3, 4), None);
}

#[test]
fn test_groups_by_register_number_and_what_cannot_be_saved() {
    assert_eq!(
        (
            variant_for(1, 2),
            variant_for(2, 2),
            variant_for(7, 2),
            variant_for(8, 1)
        ),
        (0, 1, 0, 0)
    );
    let w = Worksheet {
        title: "Karta".into(),
        tasks: vec![sheet_task("guided", "A", 1)],
    };
    let ok = from_worksheet(&w, false);
    let broken = |f: &dyn Fn(&mut Built)| {
        let mut b = ok.clone();
        f(&mut b);
        validate(&b)
    };
    assert_eq!(broken(&|b| b.title = " ".into()), Err("invalid_homework"));
    assert_eq!(
        broken(&|b| b.variants[0].tasks[0].kind = "essay".into()),
        Err("invalid_homework")
    );
    assert_eq!(
        broken(&|b| b.variants[0].tasks[0].n = 2),
        Err("invalid_homework")
    );
    assert_eq!(broken(&|b| b.key[0].items.clear()), Err("invalid_homework"));
    assert_eq!(
        broken(&|b| b.key[0].name = "B".into()),
        Err("invalid_homework")
    );
    assert_eq!(
        broken(&|b| {
            b.variants[0].tasks[0].kind = "choice".into();
            b.variants[0].tasks[0].options = opts(&["tylko jedna"]);
        }),
        Err("invalid_homework")
    );
    assert_eq!(
        broken(&|b| {
            b.variants[0].tasks[0].kind = "choice".into();
            b.variants[0].tasks[0].options = opts(&["a", "b"]);
            b.key[0].items[0].correct = Some(2);
        }),
        Err("invalid_homework")
    );
}

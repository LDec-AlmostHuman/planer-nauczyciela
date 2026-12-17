//! A pupil's version of a homework's tasks: what it keeps, what it may not say, and what stays of
//! it when the teacher changes the class's tasks.

use super::*;

fn task(n: u16, kind: &str, text: &str) -> Task {
    Task {
        n,
        kind: kind.into(),
        text: text.into(),
        options: if kind == "choice" {
            vec!["Adam Mickiewicz".into(), "Juliusz Słowacki".into()]
        } else {
            vec![]
        },
        points: 2,
        steps: vec![],
        hints: vec![],
    }
}

fn item(n: u16, answer: &str) -> KeyItem {
    KeyItem {
        n,
        answer: answer.into(),
        correct: None,
    }
}

fn own(n: u16, instruction: &str, steps: &[&str]) -> OwnTask {
    OwnTask {
        n,
        instruction: instruction.into(),
        steps: steps.iter().map(ToString::to_string).collect(),
        hints: vec![],
    }
}

#[test]
fn test_extra_time_is_half_to_the_next_five() {
    let all = [(45, 25), (60, 30), (10, 5), (125, 65), (1, 5), (0, 0)];
    for (m, want) in all {
        assert_eq!(suggested_extra(m), want, "{m}");
    }
}

#[test]
fn test_only_the_words_change() {
    let class = [
        task(1, "choice", "Kto napisał „Dziady”?"),
        task(2, "open", "Opisz."),
    ];
    let mine = [own(
        1,
        "Wybierz autora „Dziadów”.",
        &["Przeczytaj oba nazwiska."],
    )];
    let got = apply(&class, &mine);
    assert_eq!(got[0].text, "Wybierz autora „Dziadów”.");
    assert_eq!((&got[0].options, got[0].points), (&class[0].options, 2));
    assert_eq!(got[1], class[1], "not made yet: the class's");
    assert_eq!(missing(&class, &mine), [2]);
    assert_eq!(own_tasks(&materials(&mine)), mine);
}

#[test]
fn test_the_answer_is_not_said_and_the_data_stays() {
    let class = [
        task(1, "choice", "Kto napisał „Dziady”?"),
        task(
            2,
            "calc",
            "Pociąg jedzie 3 godziny po 80 km. Ile km przejedzie?",
        ),
    ];
    let key = [item(1, "a) Adam Mickiewicz"), item(2, "240")];
    let s = source(&class, &key, true, &[1, 2]);
    let one = |o: OwnTask| check_task(&s["tasks"][o.n as usize - 1], &o);
    assert!(one(own(1, "Kto jest autorem „Dziady”?", &["Pomyśl o epoce."])).is_ok());
    assert!(
        one(own(
            1,
            "Kto jest autorem „Dziady”?",
            &["To Adam Mickiewicz."]
        ))
        .is_err()
    );
    assert!(one(own(2, "3 godziny po 80 km. Ile km?", &["Pomnóż."])).is_ok());
    assert!(one(own(2, "3 godziny po 80 km. Ile km?", &["Wyjdzie 240."])).is_err());
    assert!(
        one(own(2, "Pociąg jedzie 3 godziny. Ile km?", &[])).is_err(),
        "80 is lost"
    );
    // A test's key says only the letter.
    let letter = [
        KeyItem {
            correct: Some(0),
            ..item(1, "A")
        },
        item(2, "240"),
    ];
    let s2 = source(&class, &letter, true, &[1]);
    assert_eq!(s2["tasks"][0]["answer"], "A) Adam Mickiewicz");
    let told = own(1, "Kto jest autorem „Dziady”?", &["To Adam Mickiewicz."]);
    assert!(check_task(&s2["tasks"][0], &told).is_err());
    let same: Vec<OwnTask> = class.iter().map(|t| own(t.n, &t.text, &[])).collect();
    assert!(check_all(&s, &same).is_err(), "the class's sent back");
    assert!(check_all(&s, &same[..1]).is_err(), "a task is missing");
}

#[test]
fn test_a_changed_task_leaves_the_version_and_a_moved_one_stays() {
    let was = [
        task(1, "open", "A"),
        task(2, "open", "B"),
        task(3, "open", "C"),
    ];
    let key = [item(1, "a"), item(2, "b"), item(3, "c")];
    let mine = [own(1, "a1", &[]), own(2, "b1", &[]), own(3, "c1", &[])];
    // B's text changed; C moved to the front; A's key changed.
    let now = [
        task(1, "open", "C"),
        task(2, "open", "A"),
        task(3, "open", "B!"),
    ];
    let now_key = [item(1, "c"), item(2, "a, inaczej"), item(3, "b")];
    let left = still_valid((&was, &key), (&now, &now_key), &mine);
    assert_eq!(left, [own(1, "c1", &[])]);
    assert_eq!(merge(&left, vec![own(2, "a2", &[])]).len(), 2);
}

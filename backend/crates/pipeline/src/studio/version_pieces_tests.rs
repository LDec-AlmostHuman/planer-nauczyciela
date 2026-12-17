//! A version made a piece at a time: which pieces, what each request says, what is checked and
//! what stays the teacher's.

use super::*;
use domain::adapt::version::VersionLesson;

fn needs(codes: &[&str]) -> VersionNeeds {
    VersionNeeds {
        needs: codes.iter().map(ToString::to_string).collect(),
        note: String::new(),
        choices: None,
    }
}

fn sheet(n: usize) -> Value {
    let tasks: Vec<Value> = (1..=n)
        .map(|i| {
            json!({ "kind": "independent", "instruction": format!("Zadanie {i}: a) „jeden dom” b) „dwa domy”"),
                "steps": [], "hints": [], "answer": "A", "lines": 3, "part": "B", "minutes": 4, "points": 2 })
        })
        .collect();
    json!({ "title": "Karta", "tasks": tasks })
}

#[test]
fn test_a_worksheet_is_made_task_by_task() {
    let p = needs(&["step_by_step", "fewer_tasks"]);
    let all = pieces("worksheet", &sheet(10), &p).unwrap();
    let which: Vec<&str> = all
        .iter()
        .map(|x| x.source["instruction"].as_str().unwrap())
        .collect();
    assert_eq!(all.len(), 5);
    assert!(which[0].starts_with("Zadanie 1:") && which[4].starts_with("Zadanie 9:"));
    assert_eq!(all[0].schema["properties"]["steps"]["minItems"], 2);
    let t = VersionTask {
        lesson: VersionLesson {
            subject: "Język polski".into(),
            class: "klasa 4".into(),
            stage: String::new(),
            topic: "Inwokacja".into(),
        },
        kind: "worksheet".into(),
        source: sheet(10),
        pupil: p,
    };
    let (a, b) = (ask(&t, &all[0]), ask(&t, &all[1]));
    let same = a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count();
    assert!(
        same > a.find("dla całej klasy (JSON)").unwrap(),
        "one prompt cache: {a}"
    );
    assert!(!a.contains("Zadanie 3:"), "only its own task: {a}");
}

#[test]
fn test_a_note_and_the_examples_have_their_rest_in_one_piece() {
    let section = json!({ "title": "T", "text": "X.", "points": [] });
    let note = json!({ "title": "N", "sections": [section, section], "terms": [],
        "remember": ["R1", "R2"] });
    let all = pieces("note", &note, &needs(&["shorter_texts"])).unwrap();
    assert_eq!(
        all.iter().map(|x| x.list).collect::<Vec<_>>(),
        ["sections", "sections", ""]
    );
    assert_eq!(all[0].schema["properties"]["text"]["maxLength"], 1000);
    assert_eq!(
        all[2].schema["required"],
        json!(["remember"]),
        "no terms in the class's note"
    );
    let example = json!({ "title": "E", "situation": "S", "analysis": "A", "shows": "W" });
    let case =
        json!({ "title": "C", "description": "D", "table": [["a"], ["b"]], "questions": [] });
    let source = json!({ "title": "P", "examples": vec![example; 7], "case_study": case });
    let all = pieces("examples", &source, &needs(&["fewer_tasks"])).unwrap();
    assert_eq!(all.len(), 4);
    assert_eq!(
        all[0].schema["required"],
        json!(["analysis", "shows"]),
        "the data stays the class's"
    );
    let mut lost = all[3].source.clone();
    assert_eq!(check(&all[3], &lost), Ok(()));
    lost["case_study"]["table"] = json!([["a"]]);
    assert!(check(&all[3], &lost).is_err());
    assert_eq!(pieces("examples", &source, &needs(&[])).unwrap().len(), 8);
    assert!(pieces("exit_ticket", &json!({}), &needs(&[])).is_none());
}

#[test]
fn test_the_points_and_the_part_stay_the_teachers() {
    let source = sheet(1)["tasks"][0].clone();
    let mut own = json!({ "kind": "worked", "instruction": "I", "steps": ["1. Przeczytaj 3 wersy.", "Krok 2"], "hints": [],
        "answer": "A", "lines": 1, "part": "C", "minutes": 40, "points": 9 });
    teachers(&source, &mut own, &needs(&["more_time"]));
    assert_eq!(
        (
            &own["part"],
            &own["points"],
            &own["lines"],
            &own["minutes"],
            &own["kind"]
        ),
        (
            &json!("B"),
            &json!(2),
            &json!(3),
            &json!(6),
            &json!("guided")
        )
    );
    assert_eq!(own["steps"], json!(["Przeczytaj 3 wersy.", "Krok 2"]));
}

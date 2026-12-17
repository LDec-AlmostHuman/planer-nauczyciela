//! Phase 23 Stage 3, step A5: a homework adapted to the pupils - each number with a profile gets its
//! own words for the same tasks once the teacher approved them, and more time where the profile says
//! so; the key, the points and the automatic check are the class's.

mod common;

use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use common::homework::{Class, EXAM, class, given, sign_in};
use common::{Env, d, env};
use serde_json::{Value, json};

async fn needs(e: &Env, c: &Class, number: i16, needs: &[&str]) {
    let url = format!("/api/classes/{}/profiles/{number}", c.id);
    let v = e
        .put_json(&c.teacher, &url, json!({ "needs": needs, "note": "" }))
        .await;
    assert!(v.is_array(), "{v}");
}

fn exam(adapt: bool) -> Value {
    json!({ "from": "exam", "text": EXAM, "title": "Sprawdzian", "adapt": adapt })
}

fn states(v: &Value) -> Vec<(i64, String)> {
    v["pupils"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            let status = p["version"]["status"].as_str().unwrap_or("none");
            (p["number"].as_i64().unwrap(), status.to_string())
        })
        .collect()
}

/// The homework's settings as the page sends them back, with a change.
fn body(v: &Value, change: impl FnOnce(&mut Value)) -> Value {
    let mut b = json!({});
    for k in [
        "title",
        "intro",
        "variants",
        "key",
        "scale",
        "opens_at",
        "closes_at",
        "minutes",
        "block_paste",
        "adapt",
        "extra_minutes",
    ] {
        b[k] = v[k].clone();
    }
    change(&mut b);
    b
}

async fn start(e: &Env, c: &Class, one: &str, number: usize) -> (String, Value) {
    let cookie = sign_in(e, c, number).await;
    let url = format!(
        "{}/homework/{}/start",
        c.pupil,
        one.rsplit('/').next().unwrap()
    );
    let (st, v, _) = e.call("POST", &url, Some(&cookie), None).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    (cookie, v)
}

fn minutes_left(v: &Value) -> i64 {
    let due: DateTime<Utc> = v["due_at"].as_str().unwrap().parse().unwrap();
    (due - Utc::now()).num_seconds().div_euclid(60) + 1
}

#[tokio::test]
async fn test_the_same_tasks_in_the_pupils_words_and_more_time() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "hv1").await;
    needs(&e, &c, 1, &["step_by_step"]).await;
    needs(&e, &c, 2, &["more_time"]).await;
    let (one, h) = given(&e, &c, exam(true), Some(40)).await;
    // `given` sends no switch, so it is off; the page sends both.
    assert_eq!(h["adapt"], false);
    let h = e
        .put_json(
            &c.teacher,
            &one,
            body(&h, |b| {
                b["adapt"] = json!(true);
                b["extra_minutes"] = json!(20);
            }),
        )
        .await;
    assert_eq!(
        (&h["adapt"], &h["extra_minutes"]),
        (&json!(true), &json!(20)),
        "{h}"
    );

    let url = format!("{one}/versions");
    let v = e.get_json(&c.teacher, &url).await;
    assert_eq!(states(&v), [(1, "none".to_string())], "{v}");
    assert_eq!(v["more_time"], json!([2]), "the clock's, not a version");
    let v = e.post_json(&c.teacher, &url, Some(json!({}))).await;
    assert_eq!(states(&v), [(1, "queued".to_string())]);
    e.drain().await;
    let v = e.get_json(&c.teacher, &url).await;
    assert_eq!(states(&v), [(1, "done".to_string())], "{v}");

    // Side by side: the words differ, the options, points and key are the class's.
    let p = e.get_json(&c.teacher, &format!("{url}/1")).await;
    assert_eq!(p["tasks"].as_array().unwrap().len(), 3);
    assert_ne!(p["tasks"][0]["text"], p["class"][0]["text"]);
    for k in ["options", "points", "kind", "n"] {
        assert_eq!(p["tasks"][0][k], p["class"][0][k], "{k}");
    }
    // Corrected by hand, then approved.
    let mine = json!({ "task": { "n": 3, "instruction": "Jaki jest bohater romantyczny? Napisz 3 zdania.",
        "steps": [" Wypisz cechy. ", ""], "hints": [] } });
    let p = e.put_json(&c.teacher, &format!("{url}/1"), mine).await;
    assert_eq!(p["tasks"][2]["steps"], json!(["Wypisz cechy."]), "{p}");
    let bad = json!({ "task": { "n": 9, "instruction": "x" } });
    let (st, v, _) = e
        .call("PUT", &format!("{url}/1"), Some(&c.teacher), Some(bad))
        .await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::BAD_REQUEST, &json!("invalid_homework"))
    );
    let ok = json!({ "approved": true });
    let v = e
        .post_json(&c.teacher, &format!("{url}/approve"), Some(ok))
        .await;
    assert!(v["pupils"][0]["version"]["approved_at"].is_string(), "{v}");

    // Number 1: own words, the class's time. Number 2: more time, the class's words.
    let (me, w1) = start(&e, &c, &one, 1).await;
    assert_eq!(
        w1["tasks"][2]["text"],
        "Jaki jest bohater romantyczny? Napisz 3 zdania."
    );
    assert_eq!(
        (&w1["minutes"], minutes_left(&w1)),
        (&json!(40), 40),
        "{w1}"
    );
    let (_, w2) = start(&e, &c, &one, 2).await;
    assert_eq!(
        w2["tasks"][2]["text"],
        "Opisz bohatera romantycznego. (3 pkt)".trim_end_matches(" (3 pkt)")
    );
    assert_eq!(
        (&w2["minutes"], minutes_left(&w2)),
        (&json!(60), 60),
        "{w2}"
    );
    let text = w1.to_string();
    assert!(!text.contains("Buntownik"), "no key: {text}");

    // The check uses the class's key; the teacher sees the pupil's own tasks beside the answers.
    let id = one.rsplit('/').next().unwrap();
    let work = format!("{}/homework/{id}", c.pupil);
    let answers = json!({ "answers": { "1": 0, "2": "1822", "3": "Samotny buntownik." } });
    let (st, v, _) = e
        .call("POST", &format!("{work}/submit"), Some(&me), Some(answers))
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let r = e.get_json(&c.teacher, &format!("{one}/work")).await;
    assert_eq!(r["items"][0]["auto_points"], 3, "{r}");
    assert_eq!(
        r["items"][0]["own_tasks"][2]["text"],
        w1["tasks"][2]["text"]
    );
    assert_eq!(r["items"][1]["own_tasks"], Value::Null);

    // Started: "Przygotuj ponownie" leaves it, and withdrawing the approval changes nothing there.
    let v = e
        .post_json(&c.teacher, &url, Some(json!({ "numbers": [1] })))
        .await;
    assert_eq!(v["pupils"][0]["started"], true);
    assert_eq!(states(&v), [(1, "done".to_string())]);
    let back = json!({ "approved": false });
    e.post_json(&c.teacher, &format!("{url}/approve"), Some(back))
        .await;
    let again = e.call("GET", &work, Some(&me), None).await.1;
    assert_eq!(again["tasks"][2]["text"], w1["tasks"][2]["text"]);
}

#[tokio::test]
async fn test_a_changed_task_is_made_again_and_the_switch_off_gives_the_classes() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "hv2").await;
    needs(&e, &c, 1, &["plain_language", "more_time"]).await;
    let h = e.post_json(&c.teacher, &c.hw, Some(exam(true))).await;
    assert_eq!(h["adapt"], true, "{h}");
    let one = format!("{}/{}", c.hw, h["id"].as_str().unwrap());
    let url = format!("{one}/versions");
    e.post_json(&c.teacher, &url, Some(json!({}))).await;
    e.drain().await;
    let ok = json!({ "approved": true });
    e.post_json(&c.teacher, &format!("{url}/approve"), Some(ok.clone()))
        .await;

    // The title alone changes nothing; a task's text takes the approval back, that task only.
    let h = e
        .put_json(
            &c.teacher,
            &one,
            body(&h, |b| b["title"] = json!("Kartkówka")),
        )
        .await;
    let v = e.get_json(&c.teacher, &url).await;
    assert!(v["pupils"][0]["version"]["approved_at"].is_string(), "{v}");
    let text = json!("Opisz bohatera „Dziadów” cz. III.");
    let h = e
        .put_json(
            &c.teacher,
            &one,
            body(&h, |b| b["variants"][0]["tasks"][2]["text"] = text.clone()),
        )
        .await;
    let v = e.get_json(&c.teacher, &url).await;
    let ver = &v["pupils"][0]["version"];
    assert_eq!(
        (&ver["status"], &ver["error"]),
        (&json!("failed"), &json!("tasks_changed"))
    );
    assert!(ver["approved_at"].is_null());
    let p = e.get_json(&c.teacher, &format!("{url}/1")).await;
    assert_ne!(p["tasks"][0]["text"], p["class"][0]["text"], "kept");
    assert_eq!(p["tasks"][2]["text"], text, "the class's until made again");
    e.post_json(&c.teacher, &url, Some(json!({}))).await;
    e.drain().await;
    let p = e.get_json(&c.teacher, &format!("{url}/1")).await;
    assert_ne!(p["tasks"][2]["text"], text, "{p}");
    e.post_json(&c.teacher, &format!("{url}/approve"), Some(ok))
        .await;

    // The switch off: the class's tasks and time, and no new versions.
    let now = Utc::now();
    e.put_json(
        &c.teacher,
        &one,
        body(&h, |b| {
            b["adapt"] = json!(false);
            b["extra_minutes"] = json!(15);
            b["minutes"] = json!(30);
            b["opens_at"] = json!((now - chrono::Duration::minutes(1)).to_rfc3339());
            b["closes_at"] = json!((now + chrono::Duration::days(1)).to_rfc3339());
        }),
    )
    .await;
    let (st, v, _) = e
        .call("POST", &url, Some(&c.teacher), Some(json!({})))
        .await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::BAD_REQUEST, &json!("homework_not_adapted"))
    );
    e.post_json(&c.teacher, &format!("{one}/give"), None).await;
    let (_, w) = start(&e, &c, &one, 1).await;
    assert_eq!(
        (&w["tasks"][2]["text"], &w["minutes"]),
        (&text, &json!(30)),
        "{w}"
    );

    // Another teacher, and the module off.
    let other = class(&e, "hv2b").await;
    for path in ["", "/1", "/chat"] {
        let st = e
            .call("GET", &format!("{url}{path}"), Some(&other.teacher), None)
            .await
            .0;
        assert_eq!(st, StatusCode::NOT_FOUND, "{path}");
    }
    let e = e.with_config(|c| c.adaptation = false);
    assert_eq!(
        e.call("GET", &url, Some(&c.teacher), None).await.0,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn test_more_time_is_added_to_the_windows_end_too() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "hv3").await;
    needs(&e, &c, 2, &["more_time"]).await;
    let (one, h) = given(&e, &c, exam(true), Some(40)).await;
    let end = Utc::now() + chrono::Duration::minutes(30);
    let b = body(&h, |b| {
        b["adapt"] = json!(true);
        b["extra_minutes"] = json!(20);
        b["closes_at"] = json!(end.to_rfc3339());
    });
    e.put_json(&c.teacher, &one, b).await;
    let (_, w1) = start(&e, &c, &one, 1).await;
    assert_eq!(minutes_left(&w1), 30, "the window's end: {w1}");
    let (_, w2) = start(&e, &c, &one, 2).await;
    assert_eq!(minutes_left(&w2), 50, "{w2}");
    let until = |v: &Value| v["work_until"].as_str().unwrap().parse::<DateTime<Utc>>();
    let more = until(&w2).unwrap() - until(&w1).unwrap();
    assert_eq!(more.num_minutes(), 20, "said before the start too");
}

#[tokio::test]
async fn test_versions_of_a_homework_in_the_teachers_own_chat() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "hv4").await;
    let e = e.with_config(|c| c.kit_ai = "chat".into());
    needs(&e, &c, 1, &["plain_language"]).await;
    needs(&e, &c, 2, &["step_by_step"]).await;
    let h = e.post_json(&c.teacher, &c.hw, Some(exam(true))).await;
    let url = format!("{}/{}/versions", c.hw, h["id"].as_str().unwrap());
    e.post_json(&c.teacher, &url, Some(json!({}))).await;
    e.drain().await;
    let v = e.get_json(&c.teacher, &url).await;
    let wait = [(1, "paste".to_string()), (2, "paste".to_string())];
    assert_eq!(states(&v), wait, "{v}");
    let p = e.get_json(&c.teacher, &format!("{url}/chat")).await;
    assert_eq!(p["versions"], 2, "{p}");
    let text = p["text"].as_str().unwrap();
    assert!(
        text.contains("grupa A (JSON)") && !text.contains("grupa B"),
        "{text}"
    );
    let code = |n: usize| {
        let id = v["pupils"][n]["version"]["id"].as_str().unwrap();
        format!("wersja_{}", &id[..8])
    };
    assert!(text.contains(&code(0)) && text.contains(&code(1)));

    // Number 1 whole; number 2 with a step that says the answer: that task waits.
    let task = |n: u16, instruction: &str, step: &str| json!({ "n": n, "instruction": instruction, "steps": [step, "Zapisz."], "hints": [] });
    let good = json!([
        task(
            1,
            "Kto jest autorem „Dziadów”, czyli „Dziady”?",
            "Przeczytaj nazwiska."
        ),
        task(
            2,
            "Podaj rok wydania „Ballady i romanse”.",
            "Przypomnij sobie początek romantyzmu."
        ),
        task(3, "Jaki jest bohater romantyczny?", "Wypisz cechy.")
    ]);
    let mut bad = good.clone();
    bad[0]["steps"] = json!(["To Adam Mickiewicz."]);
    let answer = json!({ code(0): { "tasks": good }, code(1): { "tasks": bad } });
    let chat = format!("{url}/chat");
    let r = e
        .post_json(
            &c.teacher,
            &chat,
            Some(json!({ "text": answer.to_string() })),
        )
        .await;
    assert_eq!((&r["done"], &r["waiting"]), (&json!(1), &json!(1)), "{r}");
    let why = r["list"]["pupils"][1]["version"]["chat_error"]
        .as_str()
        .unwrap();
    assert!(why.starts_with("zadanie 1"), "{why}");
    let p = e.get_json(&c.teacher, &format!("{chat}?number=2")).await;
    let text = p["text"].as_str().unwrap();
    assert!(
        text.contains("Kto napisał") && !text.contains("Opisz bohatera"),
        "{text}"
    );
    let last = json!({ "tasks": [good[0]] }).to_string();
    let r = e
        .post_json(&c.teacher, &chat, Some(json!({ "text": last })))
        .await;
    assert_eq!((&r["done"], &r["waiting"]), (&json!(1), &json!(0)), "{r}");
}

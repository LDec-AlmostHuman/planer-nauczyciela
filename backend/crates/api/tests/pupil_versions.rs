//! Phase 23 Stage 3, step A3: sharing a lesson makes a version for every pupil whose profile asks
//! for one; the teacher looks at it and approves it, and only then the pupil gets it.

mod common;

use axum::http::StatusCode;
use common::homework::{Class, class, sign_in};
use common::{Env, d, env};
use domain::adapt::version::of_kind;
use serde_json::{Map, Value, json};

async fn needs(e: &Env, c: &Class, number: i16, needs: &[&str], note: &str) {
    let url = format!("/api/classes/{}/profiles/{number}", c.id);
    let v = e
        .put_json(&c.teacher, &url, json!({ "needs": needs, "note": note }))
        .await;
    assert!(v.is_array(), "{v}");
}

fn design(c: &Class) -> String {
    format!("/api/studio/designs/{}", c.design)
}

async fn versions(e: &Env, c: &Class) -> Value {
    e.get_json(&c.teacher, &format!("{}/versions", design(c)))
        .await
}

/// Number and status of each version of the list.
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

async fn lesson(e: &Env, c: &Class, pupil: Option<&str>) -> Value {
    let url = format!("{}/lessons/{}", c.pupil, c.design);
    e.call("GET", &url, pupil, None).await.1
}

fn tasks(materials: &Value) -> usize {
    of_kind(materials, "worksheet").unwrap()["tasks"]
        .as_array()
        .unwrap()
        .len()
}

#[tokio::test]
async fn test_a_version_is_made_on_sharing_and_seen_once_approved() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "pv1").await;
    needs(&e, &c, 1, &["fewer_tasks", "shorter_texts"], "").await;
    // Larger print is the page's: the class's lesson, no version.
    needs(&e, &c, 3, &["large_print"], "").await;
    let url = design(&c);
    let before = e.get_json(&c.teacher, &format!("{url}/share")).await;
    assert_eq!(before["versions"]["pupils"], 1, "{before}");
    let share = e.post_json(&c.teacher, &format!("{url}/share"), None).await;
    assert_eq!(share["versions"]["working"], 1, "{share}");
    e.drain().await;
    let v = versions(&e, &c).await;
    assert_eq!(states(&v), [(1, "done".to_string())], "{v}");
    assert_eq!(
        v["kinds"],
        json!(["note", "examples", "worksheet", "exit_ticket"])
    );
    assert_eq!(v["pupils"][0]["version"]["kinds"], v["kinds"]);

    // Not approved: the class's lesson, said to be number 1's visit.
    let me = sign_in(&e, &c, 1).await;
    let seen = lesson(&e, &c, Some(&me)).await;
    assert_eq!((&seen["own"], &seen["pupil"]), (&json!(false), &json!(1)));
    let full = tasks(&seen["materials"]);

    // The teacher's preview has the answers and the class's material beside it.
    let one = e.get_json(&c.teacher, &format!("{url}/versions/1")).await;
    assert_eq!(tasks(&one["materials"]), 3, "{one}");
    assert_eq!(tasks(&one["class"]), full);
    assert!(of_kind(&one["materials"], "worksheet").unwrap()["tasks"][0]["answer"].is_string());

    let approve = format!("{url}/versions/approve");
    let v = e
        .post_json(&c.teacher, &approve, Some(json!({ "approved": true })))
        .await;
    assert!(v["pupils"][0]["version"]["approved_at"].is_string(), "{v}");
    let seen = lesson(&e, &c, Some(&me)).await;
    assert_eq!(seen["own"], true);
    assert_eq!(tasks(&seen["materials"]), 3);
    let text = seen["materials"].to_string();
    assert!(
        !text.contains("Odpowiedź z uzasadnieniem"),
        "no key: {text}"
    );
    assert!(
        of_kind(&seen["materials"], "presentation").is_some(),
        "the class's"
    );
    assert!(of_kind(&seen["materials"], "adapted").is_none());
    // Others, and a visit without signing in, get the class's.
    let two = sign_in(&e, &c, 2).await;
    for cookie in [None, Some(two.as_str())] {
        let seen = lesson(&e, &c, cookie).await;
        assert_eq!(seen["own"], false);
        assert_eq!(tasks(&seen["materials"]), full);
    }

    // Sharing the same lesson again keeps the version and makes the ones missing.
    needs(&e, &c, 2, &["plain_language"], "").await;
    e.post_json(&c.teacher, &format!("{url}/share"), None).await;
    let v = versions(&e, &c).await;
    assert_eq!(
        states(&v),
        [(1, "done".to_string()), (2, "queued".to_string())]
    );
    assert!(v["pupils"][0]["version"]["approved_at"].is_string(), "{v}");
    e.drain().await;

    // A changed profile says so; "Przygotuj ponownie" takes it as it is now.
    needs(&e, &c, 1, &["step_by_step"], "lubi sport").await;
    let v = versions(&e, &c).await;
    assert_eq!(v["pupils"][0]["version"]["outdated"], true);
    let v = e
        .post_json(
            &c.teacher,
            &format!("{url}/versions"),
            Some(json!({ "numbers": [1] })),
        )
        .await;
    assert_eq!(v["pupils"][0]["version"]["status"], "queued", "{v}");
    assert_eq!(lesson(&e, &c, Some(&me)).await["own"], false);
    e.drain().await;
    let one = e.get_json(&c.teacher, &format!("{url}/versions/1")).await;
    assert_eq!(tasks(&one["materials"]), full, "all the tasks again");

    // Approval taken back.
    e.post_json(&c.teacher, &approve, Some(json!({ "approved": true })))
        .await;
    assert_eq!(lesson(&e, &c, Some(&me)).await["own"], true);
    e.post_json(
        &c.teacher,
        &approve,
        Some(json!({ "numbers": [1], "approved": false })),
    )
    .await;
    assert_eq!(lesson(&e, &c, Some(&me)).await["own"], false);
    assert_eq!(lesson(&e, &c, Some(&two)).await["own"], true);
}

#[tokio::test]
async fn test_a_changed_study_set_ends_the_versions_and_sharing_alone_makes_none() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "pv2").await;
    needs(&e, &c, 1, &["plain_language"], "").await;
    let url = design(&c);
    // Without the tick for a paid key only the lesson is shared.
    let s = e
        .post_json(
            &c.teacher,
            &format!("{url}/share"),
            Some(json!({ "versions": false })),
        )
        .await;
    assert_eq!(
        (&s["versions"]["todo"], &s["versions"]["working"]),
        (&json!(1), &json!(0))
    );
    assert_eq!(states(&versions(&e, &c).await), [(1, "none".to_string())]);
    let v = e
        .post_json(&c.teacher, &format!("{url}/versions"), Some(json!({})))
        .await;
    assert_eq!(states(&v), [(1, "queued".to_string())]);
    e.drain().await;
    e.post_json(
        &c.teacher,
        &format!("{url}/versions/approve"),
        Some(json!({ "approved": true })),
    )
    .await;

    // The class's note changes: the old version goes when the lesson is updated.
    sqlx::query("UPDATE lesson_materials SET content = jsonb_set(content, '{title}', '\"Nowa\"') WHERE design_id = $1::uuid AND kind = 'note'")
        .bind(&c.design)
        .execute(&e.owner)
        .await
        .unwrap();
    let me = sign_in(&e, &c, 1).await;
    assert_eq!(
        lesson(&e, &c, Some(&me)).await["own"],
        true,
        "until the update"
    );
    let s = e.post_json(&c.teacher, &format!("{url}/share"), None).await;
    assert_eq!(s["versions"]["working"], 1, "{s}");
    assert_eq!(lesson(&e, &c, Some(&me)).await["own"], false);
    e.drain().await;
    let one = e.get_json(&c.teacher, &format!("{url}/versions/1")).await;
    assert_eq!(of_kind(&one["class"], "note").unwrap()["title"], "Nowa");

    // Another teacher's lesson, an unknown number, the flag off; the number deleted.
    let other = class(&e, "pv2b").await;
    for path in ["versions", "versions/1", "versions/chat"] {
        let st = e
            .call("GET", &format!("{url}/{path}"), Some(&other.teacher), None)
            .await
            .0;
        assert_eq!(st, StatusCode::NOT_FOUND, "{path}");
    }
    let gone = format!("{url}/versions/9");
    assert_eq!(
        e.call("GET", &gone, Some(&c.teacher), None).await.0,
        StatusCode::NOT_FOUND
    );
    let seat = format!("/api/classes/{}/seats/1", c.id);
    e.call("DELETE", &seat, Some(&c.teacher), None).await;
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM pupil_versions")
        .fetch_one(&e.owner)
        .await
        .unwrap();
    assert_eq!(left, 0);
    let e = e.with_config(|c| c.adaptation = false);
    let off = format!("{url}/versions");
    assert_eq!(
        e.call("GET", &off, Some(&c.teacher), None).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        e.get_json(&c.teacher, &format!("{url}/share")).await["versions"],
        Value::Null
    );
}

/// What the teacher's chat answers for a version: the mock's materials by kind.
async fn chat_answer(class: &Value, need: &str, kinds: &[&str]) -> Value {
    let mut out = Map::new();
    for k in kinds {
        let req = llm::Request {
            tier: llm::Tier::Lessons,
            system: String::new(),
            user: String::new(),
            schema: json!({}),
            max_tokens: 0,
            hint: llm::Hint::StudioVersion {
                kind: k.to_string(),
                source: of_kind(class, k).unwrap().clone(),
                needs: vec![need.into()],
            },
        };
        let text = llm::Provider::Mock.complete(&req).await.unwrap().text;
        out.insert(k.to_string(), serde_json::from_str(&text).unwrap());
    }
    Value::Object(out)
}

#[tokio::test]
async fn test_versions_in_the_teachers_own_chat() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "pv3").await;
    needs(&e, &c, 1, &["shorter_texts"], "").await;
    needs(&e, &c, 2, &["fewer_tasks"], "Uczeń lubi mapy").await;
    let url = design(&c);
    let mode = format!("{url}/chat/mode");
    e.post_json(&c.teacher, &mode, Some(json!({ "chat": true })))
        .await;
    e.post_json(&c.teacher, &format!("{url}/share"), None).await;
    e.drain().await;
    let v = versions(&e, &c).await;
    assert_eq!(v["chat"], true);
    assert_eq!(
        states(&v),
        [(1, "paste".to_string()), (2, "paste".to_string())]
    );
    let chat = format!("{url}/versions/chat");
    let p = e.get_json(&c.teacher, &chat).await;
    assert_eq!(p["versions"], 2, "{p}");
    let text = p["text"].as_str().unwrap();
    assert!(text.contains("Uczeń lubi mapy") && text.contains("mniej zadań naraz"));
    let code = |n: usize| {
        let id = v["pupils"][n]["version"]["id"].as_str().unwrap();
        format!("wersja_{}", &id[..8])
    };
    assert!(text.contains(&code(0)) && text.contains(&code(1)));

    // Number 1 whole, number 2 without its worksheet: 1 is done, 2 waits for the rest.
    let class = e.get_json(&c.teacher, &format!("{url}/versions/1")).await["class"].clone();
    let all = ["note", "examples", "worksheet", "exit_ticket"];
    let mut answer = Map::new();
    answer.insert(code(0), chat_answer(&class, "shorter_texts", &all).await);
    answer.insert(
        code(1),
        chat_answer(&class, "fewer_tasks", &["note", "examples", "exit_ticket"]).await,
    );
    let text = format!("Proszę:\n```json\n{}\n```", Value::Object(answer));
    let r = e
        .post_json(&c.teacher, &chat, Some(json!({ "text": text })))
        .await;
    assert_eq!((&r["done"], &r["waiting"]), (&json!(1), &json!(1)), "{r}");
    let p = e.get_json(&c.teacher, &format!("{chat}?number=2")).await;
    let text = p["text"].as_str().unwrap();
    assert!(
        text.contains("klasy - worksheet") && !text.contains("klasy - note"),
        "only what is missing: {text}"
    );

    // The class's own worksheet pasted back is refused with the reason; then a real one.
    let same = json!({ "worksheet": of_kind(&class, "worksheet").unwrap() }).to_string();
    let r = e
        .post_json(
            &c.teacher,
            &chat,
            Some(json!({ "text": same, "number": 2 })),
        )
        .await;
    assert_eq!(r["done"], 0, "{r}");
    let why = &r["list"]["pupils"][1]["version"]["chat_error"];
    assert!(why.as_str().unwrap().starts_with("worksheet"), "{r}");
    let good = chat_answer(&class, "fewer_tasks", &["worksheet"])
        .await
        .to_string();
    let r = e
        .post_json(&c.teacher, &chat, Some(json!({ "text": good })))
        .await;
    assert_eq!((&r["done"], &r["waiting"]), (&json!(1), &json!(0)), "{r}");
    let none = e
        .call(
            "POST",
            &chat,
            Some(&c.teacher),
            Some(json!({ "text": "{}" })),
        )
        .await;
    assert_eq!(none.1["error"], "chat_not_waiting", "{}", none.1);
}

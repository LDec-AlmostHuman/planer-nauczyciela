//! Phase 23 Stage 2, step H4: the pupil's homework - the list, the tasks only after "Rozpocznij"
//! (never the key), the start on the server's clock with the group by register number, answers
//! saved and handed in, the deadline (work left open is handed in with what was saved), and what
//! the teacher can no longer change once a pupil has started.

mod common;

use axum::http::StatusCode;
use chrono::{Duration, Utc};
use common::homework::{EXAM, class, given, sign_in};
use common::{d, env};
use serde_json::{Value, json};

#[tokio::test]
async fn test_a_pupil_starts_saves_and_hands_in() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "hp1").await;
    let (one, teacher_view) =
        given(&e, &c, json!({ "from": "exam", "text": EXAM }), Some(30)).await;
    let id = teacher_view["id"].as_str().unwrap();
    let me = sign_in(&e, &c, 1).await;
    let list = format!("{}/homework", c.pupil);
    let items = e.call("GET", &list, Some(&me), None).await.1;
    assert_eq!(
        (items[0]["id"].as_str(), items[0]["state"].as_str()),
        (Some(id), Some("todo")),
        "{items}"
    );
    // Before "Rozpocznij": no tasks.
    let work = format!("{list}/{id}");
    let v = e.call("GET", &work, Some(&me), None).await.1;
    assert!(v["tasks"].is_null() && v["seconds_left"].is_null(), "{v}");
    // Started: the tasks, never the key; the deadline from the server's start.
    let (st, v, _) = e
        .call("POST", &format!("{work}/start"), Some(&me), None)
        .await;
    assert_eq!(
        (st, v["state"].as_str(), v["variant"].as_str()),
        (StatusCode::OK, Some("started"), Some("A")),
        "{v}"
    );
    assert_eq!(v["tasks"].as_array().unwrap().len(), 3);
    let left = v["seconds_left"].as_i64().unwrap();
    assert!((1790..=1800).contains(&left), "{left}");
    let body = v.to_string();
    assert!(
        !body.contains("1822") && !body.contains("Buntownik") && !body.contains("correct"),
        "{body}"
    );
    let due = v["due_at"].clone();
    assert_eq!(
        e.call("POST", &format!("{work}/start"), Some(&me), None)
            .await
            .1["due_at"],
        due,
        "a second start changes nothing"
    );

    // Saved as the pupil writes - only answers to the tasks.
    let answers = json!({ "1": 0, "2": "1822", "3": "Samotny buntownik.", "9": "x" });
    let (st, v, _) = e
        .call(
            "PUT",
            &format!("{work}/answers"),
            Some(&me),
            Some(json!({ "answers": answers })),
        )
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(
        e.call("GET", &work, Some(&me), None).await.1["answers"],
        json!({ "1": 0, "2": "1822", "3": "Samotny buntownik." })
    );

    // The teacher can no longer change the tasks, nor take it back.
    let t = e.get_json(&c.teacher, &one).await;
    assert_eq!(
        (t["locked"].as_bool(), t["started"].as_i64()),
        (Some(true), Some(1))
    );
    let mut changed = t["variants"].clone();
    changed[0]["tasks"][2]["text"] = json!("Inne zadanie.");
    let body = json!({ "title": t["title"], "intro": t["intro"], "variants": changed, "key": t["key"], "scale": t["scale"],
        "opens_at": t["opens_at"], "closes_at": t["closes_at"], "minutes": t["minutes"], "block_paste": true });
    let (st, v, _) = e
        .call("PUT", &one, Some(&c.teacher), Some(body.clone()))
        .await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::BAD_REQUEST, &json!("homework_started"))
    );
    let (st, v, _) = e
        .call("DELETE", &format!("{one}/give"), Some(&c.teacher), None)
        .await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::BAD_REQUEST, &json!("homework_started"))
    );
    // ...but can extend the deadline.
    let mut later = body;
    later["variants"] = t["variants"].clone();
    later["closes_at"] = json!((Utc::now() + Duration::days(3)).to_rfc3339());
    assert_eq!(
        e.call("PUT", &one, Some(&c.teacher), Some(later)).await.0,
        StatusCode::OK
    );

    // "Oddaj": handed in, nothing more can be saved; no results until the teacher returns it.
    let (st, v, _) = e
        .call(
            "POST",
            &format!("{work}/submit"),
            Some(&me),
            Some(json!({ "answers": answers })),
        )
        .await;
    assert_eq!(
        (st, v["state"].as_str(), v["returned"].is_null()),
        (StatusCode::OK, Some("submitted"), true),
        "{v}"
    );
    assert!(v["submitted_at"].is_string() && v["seconds_left"].is_null());
    let (st, v, _) = e
        .call(
            "PUT",
            &format!("{work}/answers"),
            Some(&me),
            Some(json!({ "answers": {} })),
        )
        .await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::CONFLICT, &json!("time_over"))
    );
    let again = e
        .call(
            "POST",
            &format!("{work}/submit"),
            Some(&me),
            Some(json!({ "answers": {} })),
        )
        .await
        .1;
    assert_eq!(
        again["answers"]["2"], "1822",
        "a second hand-in changes nothing"
    );
    assert_eq!(
        e.get_json(&c.teacher, &c.hw).await["items"][0]["submitted"],
        1
    );

    // The automatic check is kept for the teacher (H5): 1 + 2 points, the open task waits.
    let mut tx = db::system_tx(&e.owner).await.unwrap();
    let checked: Value = sqlx::query_scalar("SELECT checked FROM homework_submissions")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let got: Vec<(Value, Value)> = checked
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["right"].clone(), c["points"].clone()))
        .collect();
    assert_eq!(
        got,
        [
            (json!(true), json!(1)),
            (json!(true), json!(2)),
            (Value::Null, json!(0))
        ]
    );
}

#[tokio::test]
async fn test_groups_by_number_the_deadline_and_the_window() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "hp2").await;
    let (_, quiz) = given(
        &e,
        &c,
        json!({ "from": "pack", "design_id": c.design, "kind": "quiz" }),
        None,
    )
    .await;
    let groups = quiz["variants"].as_array().unwrap().len();
    let qid = quiz["id"].as_str().unwrap();
    let two = sign_in(&e, &c, 2).await;
    let v = e
        .post_json(&two, &format!("{}/homework/{qid}/start", c.pupil), None)
        .await;
    assert_eq!(v["variant"], if groups > 1 { "B" } else { "A" }, "{v}");

    // The pupil's time is over: what was saved is handed in at the deadline, nothing later counts.
    let (_, exam) = given(&e, &c, json!({ "from": "exam", "text": EXAM }), Some(10)).await;
    let work = format!("{}/homework/{}", c.pupil, exam["id"].as_str().unwrap());
    let one = sign_in(&e, &c, 1).await;
    e.post_json(&one, &format!("{work}/start"), None).await;
    e.put_json(
        &one,
        &format!("{work}/answers"),
        json!({ "answers": { "2": "1822" } }),
    )
    .await;
    sqlx::query(
        "UPDATE homework_submissions SET due_at = now() - interval '1 minute' WHERE answers ? '2'",
    )
    .execute(&e.owner)
    .await
    .unwrap();
    let (st, v, _) = e
        .call(
            "PUT",
            &format!("{work}/answers"),
            Some(&one),
            Some(json!({ "answers": { "2": "1830" } })),
        )
        .await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::CONFLICT, &json!("time_over"))
    );
    let v = e.call("GET", &work, Some(&one), None).await.1;
    assert_eq!(
        (v["state"].as_str(), v["answers"]["2"].as_str()),
        (Some("submitted"), Some("1822")),
        "{v}"
    );
    assert_eq!(v["submitted_at"], v["due_at"]);

    // The window: over - "missed" and no start; not yet open or a draft - not shown at all.
    sqlx::query("UPDATE homework SET opens_at = now() - interval '2 days', closes_at = now() - interval '1 day'")
        .execute(&e.owner)
        .await
        .unwrap();
    let three = sign_in(&e, &c, 3).await;
    let items = e
        .call("GET", &format!("{}/homework", c.pupil), Some(&three), None)
        .await
        .1;
    assert!(
        items
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i["state"] == "missed"),
        "{items}"
    );
    let (st, v, _) = e
        .call("POST", &format!("{work}/start"), Some(&three), None)
        .await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::BAD_REQUEST, &json!("homework_closed"))
    );
    sqlx::query("UPDATE homework SET opens_at = now() + interval '1 day', closes_at = now() + interval '2 days'")
        .execute(&e.owner)
        .await
        .unwrap();
    assert_eq!(
        e.call("GET", &format!("{}/homework", c.pupil), Some(&three), None)
            .await
            .1,
        json!([])
    );
    assert_eq!(
        e.call("GET", &work, Some(&three), None).await.0,
        StatusCode::NOT_FOUND
    );
    e.post_json(
        &c.teacher,
        &c.hw,
        Some(json!({ "from": "exam", "text": EXAM })),
    )
    .await;
    assert_eq!(
        e.call("GET", &format!("{}/homework", c.pupil), Some(&three), None)
            .await
            .1,
        json!([]),
        "a draft is not shown"
    );
}

#[tokio::test]
async fn test_only_a_signed_in_pupil_of_the_class() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "hp3").await;
    let other = class(&e, "hp3b").await;
    let (_, v) = given(&e, &c, json!({ "from": "exam", "text": EXAM }), None).await;
    let work = format!("{}/homework/{}", c.pupil, v["id"].as_str().unwrap());
    let (st, v, _) = e
        .call("GET", &format!("{}/homework", c.pupil), None, None)
        .await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::UNAUTHORIZED, &json!("no_pupil"))
    );
    let stranger = sign_in(&e, &other, 1).await;
    assert_eq!(
        e.call("GET", &work, Some(&stranger), None).await.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        e.call("GET", &work, Some(&c.teacher), None).await.0,
        StatusCode::UNAUTHORIZED
    );
    let me = sign_in(&e, &c, 1).await;
    let e = e.with_config(|c| c.homework = false);
    assert_eq!(
        e.call("GET", &work, Some(&me), None).await.0,
        StatusCode::NOT_FOUND
    );
}

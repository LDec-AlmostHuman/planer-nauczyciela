//! Phase 23 Stage 2, step H6 (the user, 2026-12-11: "teacher should approve deleting it, so
//! automatic, but needs to mention it. Otherwise it stays and when logged in should remind every 30
//! days."): what a class holds, the question from 60 days after the school year, "Zostaw" for 30
//! days, "Usuń" at any time, and a class moved to the next year leaving its pupils' data behind.

mod common;

use axum::http::StatusCode;
use common::homework::{EXAM, class, given, sign_in};
use common::{d, env};
use serde_json::json;

#[tokio::test]
async fn test_kept_until_the_teacher_deletes_it() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "rt1").await;
    let (_, v) = given(&e, &c, json!({ "from": "exam", "text": EXAM }), None).await;
    let me = sign_in(&e, &c, 1).await;
    let pw = format!("{}/homework/{}", c.pupil, v["id"].as_str().unwrap());
    e.post_json(&me, &format!("{pw}/start"), None).await;
    let data = format!("/api/classes/{}/pupil-data", c.id);
    let held = e.get_json(&c.teacher, &data).await;
    assert_eq!(
        (
            &held["seats"],
            &held["homework"],
            &held["works"],
            &held["ask_from"],
            &held["due"]
        ),
        (
            &json!(3),
            &json!(1),
            &json!(1),
            &json!("2027-10-30"),
            &json!(false)
        ),
        "{held}"
    );
    assert_eq!(
        e.get_json(&c.teacher, "/api/homework/retention").await,
        json!([])
    );

    // A class moved to the next school year leaves its pupils' numbers and homework behind.
    let new = e
        .post_json(
            &c.teacher,
            &format!("/api/classes/{}/next-year", c.id),
            None,
        )
        .await;
    let nid = new["id"].as_str().unwrap_or_else(|| panic!("{new}"));
    let moved = e
        .get_json(&c.teacher, &format!("/api/classes/{nid}/pupil-data"))
        .await;
    assert_eq!(
        (&moved["seats"], &moved["homework"]),
        (&json!(0), &json!(0)),
        "{moved}"
    );
    assert_eq!(
        e.get_json(&c.teacher, &format!("/api/classes/{nid}/homework"))
            .await["items"],
        json!([])
    );
    assert_eq!(
        e.get_json(&c.teacher, &data).await["seats"],
        3,
        "the old class keeps them"
    );

    // Past the school year + 60 days: the teacher is asked.
    sqlx::query("UPDATE classes SET school_year = '2024/2025' WHERE id = $1::uuid")
        .bind(&c.id)
        .execute(&e.owner)
        .await
        .unwrap();
    let due = e.get_json(&c.teacher, "/api/homework/retention").await;
    assert_eq!(due.as_array().map(Vec::len), Some(1), "{due}");
    assert_eq!(
        (&due[0]["class_id"], &due[0]["works"], &due[0]["due"]),
        (&json!(c.id), &json!(1), &json!(true))
    );
    // "Zostaw": asked again 30 days later.
    let kept = e.post_json(&c.teacher, &format!("{data}/keep"), None).await;
    assert_eq!(
        (&kept["ask_from"], &kept["due"]),
        (&json!("2026-10-31"), &json!(false)),
        "{kept}"
    );
    assert_eq!(
        e.get_json(&c.teacher, "/api/homework/retention").await,
        json!([])
    );
    assert_eq!(
        e.call("GET", &pw, Some(&me), None).await.0,
        StatusCode::OK,
        "nothing deleted"
    );
    sqlx::query("UPDATE classes SET pupil_data_remind_after = '2026-10-01' WHERE id = $1::uuid")
        .bind(&c.id)
        .execute(&e.owner)
        .await
        .unwrap();
    assert_eq!(
        e.get_json(&c.teacher, "/api/homework/retention")
            .await
            .as_array()
            .map(Vec::len),
        Some(1)
    );

    // Only the class's teacher.
    let other = class(&e, "rt1b").await;
    assert_eq!(
        e.call("DELETE", &data, Some(&other.teacher), None).await.0,
        StatusCode::NOT_FOUND
    );
    // "Usuń": numbers, PINs and sessions, homework, hand-ins - also with the homework flag off.
    let e = e.with_config(|c| c.homework = false);
    let (st, gone, _) = e.call("DELETE", &data, Some(&c.teacher), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        (
            &gone["seats"],
            &gone["homework"],
            &gone["works"],
            &gone["due"]
        ),
        (&json!(0), &json!(0), &json!(0), &json!(false))
    );
    assert_eq!(
        e.get_json(&c.teacher, "/api/homework/retention").await,
        json!([])
    );
    let e = e.with_config(|c| c.homework = true);
    assert_eq!(
        e.call("GET", &pw, Some(&me), None).await.0,
        StatusCode::UNAUTHORIZED,
        "the pupil's session is gone"
    );
    assert_eq!(e.get_json(&c.teacher, &c.hw).await["items"], json!([]));
    let mut tx = db::system_tx(&e.owner).await.unwrap();
    let events: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM audit_log WHERE action LIKE 'pupil_data_%' ORDER BY id",
    )
    .fetch_all(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(events, ["pupil_data_kept", "pupil_data_deleted"]);
}

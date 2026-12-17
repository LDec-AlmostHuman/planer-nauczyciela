//! Phase 23 Stage 3, step A2: what a signed-in pupil does in a shared lesson is kept as sums per
//! part and day with the register number; nothing for a visit without signing in.

mod common;

use axum::http::StatusCode;
use common::homework::{Class, class, sign_in};
use common::{Env, d, env};
use serde_json::{Value, json};
use uuid::Uuid;

/// The class's lesson shared; its activity URL.
async fn shared(e: &Env, c: &Class) -> String {
    e.post_json(
        &c.teacher,
        &format!("/api/studio/designs/{}/share", c.design),
        None,
    )
    .await;
    format!("{}/lessons/{}/activity", c.pupil, c.design)
}

async fn send(e: &Env, url: &str, pupil: Option<&str>, body: Value) -> StatusCode {
    e.call("POST", url, pupil, Some(body)).await.0
}

async fn seat(e: &Env, c: &Class, number: i16) -> Uuid {
    sqlx::query_scalar("SELECT id FROM pupil_seats WHERE class_id = $1::uuid AND number = $2")
        .bind(&c.id)
        .bind(number)
        .fetch_one(&e.owner)
        .await
        .unwrap()
}

#[tokio::test]
async fn test_a_signed_in_pupils_time_and_checks() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "pa1").await;
    let url = shared(&e, &c).await;
    let open = json!({ "part": "note", "opened": true });
    assert_eq!(
        send(&e, &url, None, open.clone()).await,
        StatusCode::UNAUTHORIZED,
        "nobody signed in - nothing kept"
    );
    let me = sign_in(&e, &c, 1).await;
    for body in [
        open.clone(),
        json!({ "part": "note", "seconds": 30 }),
        json!({ "part": "note", "seconds": 30 }),
        // A sleeping computer's hour counts as one report at most.
        json!({ "part": "check", "seconds": 3600 }),
        json!({ "answered": false }),
        json!({ "answered": true }),
        // After the right answer more tries change nothing.
        json!({ "answered": false }),
        json!({ "ticked": [2, 3] }),
        json!({ "ticked": [9, 3] }),
    ] {
        assert_eq!(
            send(&e, &url, Some(&me), body.clone()).await,
            StatusCode::NO_CONTENT,
            "{body}"
        );
    }
    e.set_today(d(2026, 10, 2));
    assert_eq!(
        send(&e, &url, Some(&me), open.clone()).await,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        send(
            &e,
            &url,
            Some(&me),
            json!({ "part": "answer_key", "opened": true })
        )
        .await,
        StatusCode::BAD_REQUEST,
        "not a part the pupils have"
    );

    let id = seat(&e, &c, 1).await;
    let mut tx = db::system_tx(&e.owner).await.unwrap();
    let rows: Vec<(String, String, i32, i32)> = db::adapt::activity::of_seat(&mut tx, id)
        .await
        .unwrap()
        .into_iter()
        .map(|r| (r.day.to_string(), r.part, r.opens, r.seconds))
        .collect();
    assert_eq!(
        rows,
        [
            ("2026-10-01".to_string(), "check".to_string(), 0, 120),
            ("2026-10-01".to_string(), "note".to_string(), 1, 60),
            ("2026-10-02".to_string(), "note".to_string(), 1, 0),
        ]
    );
    let checks = db::adapt::activity::checks(&mut tx, id).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(checks.len(), 1);
    assert_eq!(
        (
            checks[0].tries,
            checks[0].first_right,
            checks[0].right_at.is_some(),
            checks[0].ticked,
            checks[0].items
        ),
        (2, Some(false), true, 3, 3)
    );

    // Deleting the number deletes it all.
    let one = format!("/api/classes/{}/seats/1", c.id);
    assert_eq!(
        e.call("DELETE", &one, Some(&c.teacher), None).await.0,
        StatusCode::OK
    );
    let left: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM pupil_activity) + (SELECT count(*) FROM pupil_checks)",
    )
    .fetch_one(&e.owner)
    .await
    .unwrap();
    assert_eq!(left, 0);
}

#[tokio::test]
async fn test_only_the_classs_own_shared_lessons_and_a_capped_record() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "pa2").await;
    let other = class(&e, "pa2b").await;
    let url = shared(&e, &c).await;
    let theirs = shared(&e, &other).await;
    let me = sign_in(&e, &c, 2).await;
    let open = json!({ "part": "note", "opened": true });
    assert_eq!(
        send(&e, &theirs, Some(&me), open.clone()).await,
        StatusCode::UNAUTHORIZED,
        "another class's code"
    );
    let mixed = format!("{}/lessons/{}/activity", c.pupil, other.design);
    assert_eq!(
        send(&e, &mixed, Some(&me), open.clone()).await,
        StatusCode::NOT_FOUND,
        "another class's lesson"
    );

    // A full record takes no new rows, but the ones there keep counting.
    assert_eq!(
        send(&e, &url, Some(&me), open.clone()).await,
        StatusCode::NO_CONTENT
    );
    sqlx::query(
        "INSERT INTO pupil_activity (seat_id, design_id, part, day, school_id) \
         SELECT s.id, $2::uuid, 'note', DATE '2020-01-01' + n, s.school_id FROM pupil_seats s, \
         generate_series(1, $3::int) n WHERE s.id = $1",
    )
    .bind(seat(&e, &c, 2).await)
    .bind(&c.design)
    .bind(db::adapt::activity::MAX_ROWS as i32)
    .execute(&e.owner)
    .await
    .unwrap();
    for body in [
        json!({ "part": "check", "opened": true }),
        json!({ "part": "note", "seconds": 20 }),
    ] {
        assert_eq!(
            send(&e, &url, Some(&me), body).await,
            StatusCode::NO_CONTENT
        );
    }
    let (checks, seconds): (i64, i64) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE part = 'check'), sum(seconds)::bigint FROM pupil_activity",
    )
    .fetch_one(&e.owner)
    .await
    .unwrap();
    assert_eq!((checks, seconds), (0, 20));

    let e = e.with_config(|c| c.adaptation = false);
    assert_eq!(
        send(&e, &url, Some(&me), open).await,
        StatusCode::NOT_FOUND,
        "flag off"
    );
}

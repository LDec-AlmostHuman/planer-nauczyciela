//! Phase 23 Stage 3, step A1: the zalecenia the teacher ticks per register number, the pupil's own
//! "Jak chcesz się uczyć?" kept with the number when signed in, and who sees what.

mod common;

use axum::http::StatusCode;
use common::homework::{class, sign_in};
use common::{d, env};
use serde_json::json;

#[tokio::test]
async fn test_the_teachers_needs_per_number() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "pp1").await;
    let url = format!("/api/classes/{}/profiles", c.id);
    let all = e.get_json(&c.teacher, &url).await;
    assert_eq!(all.as_array().unwrap().len(), 3);
    assert_eq!(
        all[1],
        json!({ "number": 2, "needs": [], "note": "", "choices": null })
    );

    let all = e
        .put_json(
            &c.teacher,
            &format!("{url}/2"),
            json!({ "needs": ["large_print", "more_time", "large_print"], "note": " wolniej \n pisze " }),
        )
        .await;
    assert_eq!(
        all[1],
        json!({ "number": 2, "needs": ["more_time", "large_print"], "note": "wolniej pisze", "choices": null })
    );
    for (body, error) in [
        (json!({ "needs": ["dysleksja"] }), "invalid_needs"),
        (json!({ "note": "x".repeat(301) }), "invalid_needs_note"),
    ] {
        let (st, v, _) = e
            .call("PUT", &format!("{url}/2"), Some(&c.teacher), Some(body))
            .await;
        assert_eq!(
            (st, &v["error"]),
            (StatusCode::BAD_REQUEST, &json!(error)),
            "{v}"
        );
    }
    let ask = |method: &'static str, u: String, who: String| {
        let e = &e;
        async move {
            e.call(method, &u, Some(&who), Some(json!({ "needs": [] })))
                .await
                .0
        }
    };
    assert_eq!(
        ask("PUT", format!("{url}/9"), c.teacher.clone()).await,
        StatusCode::NOT_FOUND,
        "no such number"
    );
    // Another teacher neither reads nor writes it.
    let other = class(&e, "pp1b").await;
    for (method, u) in [("GET", url.clone()), ("PUT", format!("{url}/2"))] {
        assert_eq!(
            ask(method, u, other.teacher.clone()).await,
            StatusCode::NOT_FOUND
        );
    }
    // The audit log names the number, not what is in the profile.
    let mut tx = db::system_tx(&e.owner).await.unwrap();
    let detail: String = sqlx::query_scalar(
        "SELECT detail::text FROM audit_log WHERE action = 'pupil_profile_saved'",
    )
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert!(detail.contains("\"number\": 2"), "{detail}");
    assert!(!detail.contains("large_print") && !detail.contains("wolniej"));

    // Deleting the number deletes the profile.
    let (st, _, _) = e
        .call(
            "DELETE",
            &format!("/api/classes/{}/seats/2", c.id),
            Some(&c.teacher),
            None,
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM pupil_profiles")
        .fetch_one(&e.owner)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

#[tokio::test]
async fn test_the_pupils_choices_are_kept_with_the_number() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "pp2").await;
    let me = format!("{}/pupil", c.pupil);
    let learn = format!("{me}/learn");
    let chosen = json!({ "plain": false, "steps": true, "large": false, "focus": false });
    let (st, v, _) = e.call("PUT", &learn, None, Some(chosen.clone())).await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::UNAUTHORIZED, &json!("no_pupil")),
        "only when signed in"
    );

    // Before any choice the page starts with what the zalecenia speak for; the pupil's page gets
    // neither the zalecenia nor the note.
    let pupil = sign_in(&e, &c, 1).await;
    let (_, v, _) = e.call("GET", &me, Some(&pupil), None).await;
    assert_eq!(v, json!({ "number": 1, "adapts": true, "learn": null }));
    e.put_json(
        &c.teacher,
        &format!("/api/classes/{}/profiles/1", c.id),
        json!({ "needs": ["more_time", "large_print"], "note": "sekret" }),
    )
    .await;
    let (_, v, _) = e.call("GET", &me, Some(&pupil), None).await;
    assert_eq!(
        v["learn"],
        json!({ "plain": false, "steps": false, "large": true, "focus": false })
    );
    assert!(!v.to_string().contains("sekret") && !v.to_string().contains("more_time"));

    // The pupil's own choice wins and follows the number; the teacher sees it.
    let (st, _, _) = e
        .call("PUT", &learn, Some(&pupil), Some(chosen.clone()))
        .await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let again = sign_in(&e, &c, 1).await;
    let (_, v, _) = e.call("GET", &me, Some(&again), None).await;
    assert_eq!(v["learn"], chosen);
    let all = e
        .get_json(&c.teacher, &format!("/api/classes/{}/profiles", c.id))
        .await;
    assert_eq!(
        (&all[0]["choices"], &all[0]["needs"], &all[1]["choices"]),
        (&chosen, &json!(["more_time", "large_print"]), &json!(null))
    );

    // With the flag off: as in Stage 2 - nothing is saved or shown, signing in still works.
    let e = e.with_config(|c| c.adaptation = false);
    let (_, v, _) = e.call("GET", &me, Some(&pupil), None).await;
    assert_eq!(v, json!({ "number": 1, "adapts": false, "learn": null }));
    let (st, _, _) = e.call("PUT", &learn, Some(&pupil), Some(chosen)).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _, _) = e
        .call(
            "GET",
            &format!("/api/classes/{}/profiles", c.id),
            Some(&c.teacher),
            None,
        )
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (_, v, _) = e.call("GET", &c.pupil, None, None).await;
    assert_eq!(v["adapts"], json!(false));
}

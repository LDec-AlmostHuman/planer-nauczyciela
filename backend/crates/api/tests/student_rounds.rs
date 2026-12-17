//! Phase 11 co-creation with students (CR-04): anonymous round, PII scrubbing, validation,
//! moderation, QR, proposal from the summary, closed round.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use serde_json::{Value, json};

#[tokio::test]
async fn test_round_answers_moderation_and_proposal() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("s1").await;
    let body = json!({ "class_id": class_id, "topic": "Inwokacja", "duration": 45, "start_mode": "with_students",
        "knowledge_level": "new", "sources_mode": "suggest", "round": { "options": ["Film", "Gra terenowa"], "closes_in_days": 3 } });
    let v = e.post_json(&t, "/api/studio/designs", Some(body)).await;
    assert_eq!(
        (v["status"].clone(), v["busy"].clone(), v["jobs"].clone()),
        (json!("collecting"), json!(false), json!([])),
        "{v}"
    );
    let url = format!("/api/studio/designs/{}", v["id"].as_str().unwrap());
    let token = v["round"]["token"].as_str().unwrap().to_string();
    assert_eq!(v["round"]["path"], format!("/u/{token}"));
    let public = format!("/api/public/round/{token}");

    let (st, p, _) = e.call("GET", &public, None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert!(p["question"].as_str().unwrap().contains("Inwokacja"));
    assert_eq!(
        (
            p["subject"].clone(),
            p["closed"].clone(),
            p.get("class_name").is_none()
        ),
        (json!("polski"), json!(false), true)
    );

    let answer = |b: Value| async { e.call("POST", &public, None, Some(b)).await };
    let (st, _, _) = answer(json!({ "question": "Czy Mickiewicz był na Litwie? Pisz: jan@szkola.pl", "choices": [0], "preferences": ["examples"] })).await;
    assert_eq!(st, StatusCode::OK);
    answer(json!({ "choices": [1, 1], "preferences": ["discussion", "examples"] })).await;
    for bad in [
        json!({ "choices": [5] }),
        json!({ "preferences": ["sleep"] }),
        json!({}),
        json!({ "question": "x".repeat(301) }),
    ] {
        assert_eq!(answer(bad).await.1["error"], "invalid_response");
    }

    let v = e.get_json(&t, &url).await;
    let r = &v["round"];
    assert_eq!(r["responses"], 2);
    assert_eq!(
        r["summary"]["options"],
        json!([{ "label": "Film", "count": 1 }, { "label": "Gra terenowa", "count": 1 }])
    );
    let q = &r["summary"]["questions"][0];
    assert!(
        q["text"].as_str().unwrap().contains("[usunięto]")
            && !q["text"].as_str().unwrap().contains("jan@"),
        "{q}"
    );
    let edit = e
        .put_json(&t, &format!("{url}/round"), json!({ "question": "Nowe" }))
        .await;
    assert_eq!(edit["error"], "round_has_answers");

    let rid = q["id"].as_str().unwrap();
    let v = e
        .put_json(
            &t,
            &format!("{url}/round/responses/{rid}"),
            json!({ "hidden": true }),
        )
        .await;
    assert_eq!(
        v["round"]["summary"]["options"][0]["count"], 0,
        "hidden answers are not counted"
    );
    let prefs = &v["round"]["summary"]["preferences"];
    assert!(
        prefs
            .as_array()
            .unwrap()
            .contains(&json!({ "code": "examples", "count": 1 })),
        "{prefs}"
    );

    let (st, _, _) = e
        .call(
            "GET",
            &format!("{url}/round/qr.svg?link=https://evil.example/x"),
            Some(&t),
            None,
        )
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (st, ct, svg) = e
        .bytes(
            &t,
            &format!("{url}/round/qr.svg?link=http://192.168.1.10:5190/u/{token}"),
        )
        .await;
    assert_eq!((st, ct.as_str()), (StatusCode::OK, "image/svg+xml"));
    assert!(String::from_utf8_lossy(&svg).contains("<svg"));

    let v = e
        .post_json(
            &t,
            &format!("{url}/round/propose"),
            Some(json!({ "variants": 1 })),
        )
        .await;
    assert_eq!(
        (v["status"].clone(), v["busy"].clone()),
        (json!("draft"), json!(true))
    );
    e.drain().await;
    let v = e.get_json(&t, &url).await;
    assert_eq!(v["status"], "proposed");
    let si = &v["student_input"];
    assert_eq!(
        (si["responses"].clone(), si["questions"].clone()),
        (json!(1), json!([])),
        "only visible answers: {si}"
    );
    assert_eq!(
        answer(json!({ "choices": [0] })).await.1["error"],
        "round_closed"
    );
    assert_eq!(e.call("GET", &public, None, None).await.1["closed"], true);
}

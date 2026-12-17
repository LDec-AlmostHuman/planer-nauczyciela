//! Phase 11 safeguards (CR-04): feature flag off, rate limit per IP, 30-day clean-up of answers.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use serde_json::json;
use std::sync::Arc;

#[tokio::test]
async fn test_flag_rate_limit_and_cleanup() {
    let mut e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("g1").await;
    let body = json!({ "class_id": class_id, "topic": "Ballada", "duration": 45, "start_mode": "with_students",
        "knowledge_level": "new", "sources_mode": "suggest" });
    let v = e
        .post_json(&t, "/api/studio/designs", Some(body.clone()))
        .await;
    let token = v["round"]["token"].as_str().unwrap().to_string();
    let public = format!("/api/public/round/{token}");
    assert_eq!(
        e.get_json(&t, "/api/meta/features").await["student_input"],
        true
    );
    for i in 0..10 {
        let (st, _, _) = e
            .call(
                "POST",
                &public,
                None,
                Some(json!({ "question": format!("Pytanie {i}") })),
            )
            .await;
        assert_eq!(st, StatusCode::OK);
    }
    let (st, err, _) = e
        .call(
            "POST",
            &public,
            None,
            Some(json!({ "question": "jeszcze" })),
        )
        .await;
    assert_eq!(
        (st, err["error"].clone()),
        (StatusCode::TOO_MANY_REQUESTS, json!("rate_limited"))
    );

    sqlx::query("UPDATE student_rounds SET closed_at = now() - interval '31 days'")
        .execute(&e.owner)
        .await
        .unwrap();
    let mut tx = db::system_tx(&e.owner).await.unwrap();
    assert_eq!(db::studio::rounds::cleanup(&mut tx).await.unwrap(), 10);
    tx.commit().await.unwrap();

    let mut cfg = (*e.state.config).clone();
    cfg.student_input = false;
    e.state.config = Arc::new(cfg);
    e.router = api::router(e.state.clone());
    assert_eq!(
        e.get_json(&t, "/api/meta/features").await["student_input"],
        false
    );
    assert_eq!(
        e.post_json(&t, "/api/studio/designs", Some(body)).await["error"],
        "feature_disabled"
    );
    assert_eq!(
        e.call("GET", &public, None, None).await.0,
        StatusCode::NOT_FOUND
    );
}

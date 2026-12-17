//! Phase 12 class roster (CR-01): only the class's own teacher, validation, anonymous counts,
//! deleting the list, retention after the school year, flag off.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use serde_json::json;
use std::sync::Arc;

#[tokio::test]
async fn test_roster_access_counts_and_retention() {
    let mut e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("r1").await;
    let url = format!("/api/classes/{class_id}/students");
    let add = |name: &str, needs: serde_json::Value, support: &str, ipet: bool| json!({ "name": name, "needs": needs, "support": support, "ipet": ipet });
    e.post_json(
        &t,
        &url,
        Some(add("Anna K.", json!(["dyslexia"]), "light", false)),
    )
    .await;
    e.post_json(
        &t,
        &url,
        Some(add(
            "Bartek L.",
            json!(["dyslexia", "adhd"]),
            "strong",
            true,
        )),
    )
    .await;
    let list = e
        .post_json(&t, &url, Some(add("Celina M.", json!([]), "none", false)))
        .await;
    assert_eq!(list.as_array().unwrap().len(), 3);
    assert_eq!(
        e.post_json(
            &t,
            &url,
            Some(add("X", json!(["diagnosis"]), "none", false))
        )
        .await["error"],
        "invalid_student"
    );
    assert_eq!(
        e.post_json(&t, &url, Some(add("", json!([]), "none", false)))
            .await["error"],
        "invalid_student"
    );

    let c = e.get_json(&t, &format!("{url}/profile")).await;
    assert_eq!(
        (c["students_count"].clone(), c["ipet"].clone()),
        (json!(3), json!(1))
    );
    assert_eq!(
        c["needs"],
        json!([{ "code": "dyslexia", "count": 2 }, { "code": "adhd", "count": 1 }])
    );
    assert!(
        c.to_string().find("Anna").is_none(),
        "counts carry no names"
    );

    let admin = e.login("admin@r1.pl", "admin-password-1").await;
    let (st, _, _) = e.call("GET", &url, Some(&admin), None).await;
    assert!(
        st == StatusCode::FORBIDDEN || st == StatusCode::NOT_FOUND,
        "admins do not read rosters: {st}"
    );
    let (other, _) = e.polish_class("r2").await;
    assert_ne!(
        e.call("GET", &url, Some(&other), None).await.0,
        StatusCode::OK
    );

    let sid = list[0]["id"].as_str().unwrap();
    let list = e
        .put_json(
            &t,
            &format!("{url}/{sid}"),
            add("Anna Kowalska", json!(["gifted"]), "none", false),
        )
        .await;
    assert!(
        list.as_array()
            .unwrap()
            .iter()
            .any(|s| s["name"] == "Anna Kowalska")
    );
    let (_, list, _) = e
        .call("DELETE", &format!("{url}/{sid}"), Some(&t), None)
        .await;
    assert_eq!(list.as_array().unwrap().len(), 2);

    let mut tx = db::system_tx(&e.owner).await.unwrap();
    assert_eq!(
        db::roster::cleanup(&mut tx, d(2027, 10, 29)).await.unwrap(),
        0,
        "within 60 days after 31.08.2027"
    );
    assert_eq!(
        db::roster::cleanup(&mut tx, d(2027, 11, 1)).await.unwrap(),
        2
    );
    tx.commit().await.unwrap();
    e.post_json(&t, &url, Some(add("Dorota N.", json!([]), "none", false)))
        .await;
    let (_, r, _) = e.call("DELETE", &url, Some(&t), None).await;
    assert_eq!(r["removed"], 1);

    let mut cfg = (*e.state.config).clone();
    cfg.roster = false;
    e.state.config = Arc::new(cfg);
    e.router = api::router(e.state.clone());
    assert_eq!(e.get_json(&t, &url).await["error"], "feature_disabled");
}

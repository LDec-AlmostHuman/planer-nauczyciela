//! Phase 10: a repeat for a lesson followed by lessons that already took place is inserted after
//! the last of them (the first point still ahead), never before a done lesson.

mod common;

use common::plan::{id, lessons};
use common::{d, env};
use serde_json::json;

#[tokio::test]
async fn test_repeat_goes_after_last_done_lesson() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("r1").await;
    let pid = e.ready_programme(&t, &class_id, 2).await;
    let ls = lessons(&e.plan(&t, &pid).await);
    e.put_json(
        &t,
        &format!("/api/lessons/{}/status", id(&ls[0])),
        json!({ "status": "revisit" }),
    )
    .await;
    for l in &ls[1..3] {
        e.put_json(
            &t,
            &format!("/api/lessons/{}/status", id(l)),
            json!({ "status": "done" }),
        )
        .await;
    }
    let s = e
        .post_json(&t, &format!("/api/lessons/{}/repeat", id(&ls[0])), None)
        .await;
    let after = lessons(&s);
    assert_eq!(
        (after[3]["added"].clone(), after[3]["seq"].clone()),
        (json!(true), json!(4)),
        "{s}"
    );
    assert!(
        after[3]["topic"]
            .as_str()
            .unwrap()
            .ends_with(ls[0]["topic"].as_str().unwrap())
    );
    assert_eq!(
        after[2]["date"], ls[2]["date"],
        "done lessons keep their dates"
    );
    assert_eq!(s["plan"]["free"], 1);
}

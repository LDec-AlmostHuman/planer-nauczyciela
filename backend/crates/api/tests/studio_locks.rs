//! Phase 09: protection of accepted parts - item locks, single-item regeneration, whole-material
//! lock kept by regeneration and by approving the proposal again.

mod common;

use common::{d, env};
use serde_json::json;

#[tokio::test]
async fn test_item_and_material_locks() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("l1").await;
    let url = e.ready_design(&t, &class_id).await;
    let mut edited = e.material(&t, &url, "worksheet").await["content"].clone();
    edited["tasks"][0]["instruction"] = json!("Zadanie zaakceptowane przez nauczyciela");
    e.put_json(
        &t,
        &format!("{url}/materials/worksheet"),
        json!({ "content": edited }),
    )
    .await;

    let lock = |path: &str| json!({ "path": path, "locked": true });
    let m = e
        .put_json(
            &t,
            &format!("{url}/materials/worksheet/item-lock"),
            lock("/tasks/0"),
        )
        .await;
    assert_eq!(m["locked_items"], json!(["/tasks/0"]));
    let err = e
        .put_json(
            &t,
            &format!("{url}/materials/worksheet/item-lock"),
            lock("/tasks/77"),
        )
        .await;
    assert_eq!(err["error"], "invalid_path");
    let err = e
        .post_json(
            &t,
            &format!("{url}/materials/worksheet/item-regenerate"),
            Some(json!({ "path": "/tasks/0" })),
        )
        .await;
    assert_eq!(err["error"], "item_locked");

    e.post_json(
        &t,
        &format!("{url}/materials/worksheet/item-regenerate"),
        Some(json!({ "path": "/tasks/1", "note": "krócej" })),
    )
    .await;
    e.drain().await;
    let w = e.material(&t, &url, "worksheet").await["content"].clone();
    assert!(
        w["tasks"][1]["instruction"]
            .as_str()
            .unwrap()
            .ends_with("(nowa wersja, demo)"),
        "{w}"
    );
    assert_eq!(w["tasks"][0], edited["tasks"][0]);

    e.post_json(&t, &format!("{url}/materials/worksheet/regenerate"), None)
        .await;
    e.drain().await;
    let w = e.material(&t, &url, "worksheet").await["content"].clone();
    assert_eq!(
        w["tasks"][0], edited["tasks"][0],
        "locked item survives regeneration"
    );

    let m = e
        .put_json(
            &t,
            &format!("{url}/materials/worksheet/lock"),
            json!({ "locked": true }),
        )
        .await;
    assert_eq!(m["locked"], true);
    let err = e
        .post_json(&t, &format!("{url}/materials/worksheet/regenerate"), None)
        .await;
    assert_eq!(err["error"], "material_locked");
    e.post_json(&t, &format!("{url}/approve"), None).await;
    e.drain().await;
    let v = e.get_json(&t, &url).await;
    assert_eq!(v["status"], "materials_ready");
    assert_eq!(
        e.material(&t, &url, "worksheet").await["content"],
        w,
        "locked material kept on approve"
    );
}

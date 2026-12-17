//! Phase 09: version history - undo walks back, restore keeps the current content as a version;
//! proposal history with restore.

mod common;

use common::{d, env};
use serde_json::json;

#[tokio::test]
async fn test_material_undo_restore_and_proposal_history() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("h1").await;
    let url = e.ready_design(&t, &class_id).await;
    let ws = e.material(&t, &url, "worksheet").await;
    assert_eq!(ws["versions"], 0);
    let mut edited = ws["content"].clone();
    edited["title"] = json!("Karta pracy - wersja nauczyciela");
    let m = format!("{url}/materials/worksheet");
    e.put_json(&t, &m, json!({ "content": edited })).await;

    let undone = e.post_json(&t, &format!("{m}/undo"), None).await;
    assert_eq!(
        (undone["content"].clone(), undone["versions"].clone()),
        (ws["content"].clone(), json!(0))
    );
    assert_eq!(
        e.post_json(&t, &format!("{m}/undo"), None).await["error"],
        "no_versions"
    );

    e.put_json(&t, &m, json!({ "content": edited })).await;
    let versions = e.get_json(&t, &format!("{m}/versions")).await;
    assert_eq!(versions[0]["source"], "ai");
    let vid = versions[0]["id"].as_str().unwrap();
    let restored = e
        .post_json(&t, &format!("{m}/versions/{vid}/restore"), None)
        .await;
    assert_eq!(
        (restored["content"].clone(), restored["versions"].clone()),
        (ws["content"].clone(), json!(2))
    );
    assert_eq!(
        e.get_json(&t, &format!("{m}/versions")).await[0]["source"],
        "teacher"
    );

    let mut p = e.get_json(&t, &url).await["proposal"].clone();
    let original = p["title"].clone();
    p["title"] = json!("Moja wersja");
    e.put_json(&t, &format!("{url}/proposal"), json!({ "proposal": p }))
        .await;
    let versions = e.get_json(&t, &format!("{url}/proposal/versions")).await;
    assert_eq!(
        (
            versions.as_array().unwrap().len(),
            versions[0]["source"].clone()
        ),
        (1, json!("ai"))
    );
    let vid = versions[0]["id"].as_str().unwrap();
    let v = e
        .post_json(&t, &format!("{url}/proposal/versions/{vid}/restore"), None)
        .await;
    assert_eq!(v["proposal"]["title"], original);
    assert_eq!(
        e.get_json(&t, &format!("{url}/proposal/versions")).await[0]["source"],
        "teacher"
    );
}

/// Phase 20 (the pilot teacher: "Historia wersji - skąd się biorą wersje"): approving the proposal again
/// recreates the unlocked materials - the previous ones, with the teacher's edits, stay in the
/// version history and can be restored.
#[tokio::test]
async fn test_approving_again_keeps_the_previous_materials_as_versions() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("h2").await;
    let url = e.ready_design(&t, &class_id).await;
    let ws = e.material(&t, &url, "worksheet").await;
    let mut edited = ws["content"].clone();
    edited["title"] = json!("Karta pracy - moje poprawki");
    let m = format!("{url}/materials/worksheet");
    e.put_json(&t, &m, json!({ "content": edited })).await;
    e.call("POST", &format!("{url}/approve"), Some(&t), None)
        .await;
    e.drain().await;
    let versions = e.get_json(&t, &format!("{m}/versions")).await;
    assert_eq!(versions[0]["source"], "teacher", "{versions}");
    let vid = versions[0]["id"].as_str().unwrap();
    let back = e
        .post_json(&t, &format!("{m}/versions/{vid}/restore"), None)
        .await;
    assert_eq!(back["content"]["title"], "Karta pracy - moje poprawki");
}

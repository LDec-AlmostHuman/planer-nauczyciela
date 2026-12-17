//! 2026-12-11: the plan's lessons made again - the rozkład imported again, a new outline approved -
//! deleted the old lessons, and the studio designs made from them lost their link (the class page
//! no longer showed the pack as "Gotowa", "Przygotuj w studiu" started a new one). The designs
//! now find the new lesson of their topic when exactly one lesson of the plan has it.

mod common;

use common::plan::{id, lessons};
use common::{d, env};
use serde_json::{Value, json};

/// The lesson a design is linked to, from the plan's studio status.
fn linked(status: &Value, design: &Value) -> Option<Value> {
    status
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["design_id"] == design["id"])
        .map(|x| x["lesson_id"].clone())
}

#[tokio::test]
async fn test_a_rozklad_imported_again_keeps_the_studio_designs() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("rl1").await;
    let url = format!("/api/classes/{class_id}/programme/import");
    let first = json!({ "topics": ["Inwokacja", "Księga I", "Sprawdzian", "Sprawdzian"] });
    let p = e.post_json(&t, &url, Some(first)).await;
    let pid = p["id"].as_str().unwrap().to_string();
    let ls = lessons(&e.plan(&t, &pid).await);
    let open = |l: &Value| format!("/api/studio/from-lesson/{}", id(l));
    let inwokacja = e.post_json(&t, &open(&ls[0]), None).await;
    let test = e.post_json(&t, &open(&ls[2]), None).await;
    let quick = e
        .post_json(
            &t,
            "/api/studio/designs",
            Some(json!({
                "class_id": class_id, "topic": "Księga I", "duration": 45, "start_mode": "own_idea",
                "knowledge_level": "new", "sources_mode": "suggest", "notes": ""
            })),
        )
        .await;
    assert!(quick["id"].is_string(), "{quick}");
    e.drain().await;

    // "Zastąp": a lesson before them, the same topics after.
    let again = json!({ "topics": ["Wstęp", "Inwokacja", "Księga I", "Sprawdzian", "Sprawdzian"],
                        "replace": true });
    let p = e.post_json(&t, &url, Some(again)).await;
    let pid = p["id"].as_str().unwrap().to_string();
    let ls = lessons(&e.plan(&t, &pid).await);
    let status = e
        .get_json(&t, &format!("/api/programmes/{pid}/studio"))
        .await;
    assert_eq!(
        linked(&status, &inwokacja),
        Some(ls[1]["id"].clone()),
        "{status}"
    );
    assert_eq!(
        linked(&status, &test),
        None,
        "two lessons are \"Sprawdzian\""
    );
    assert_eq!(
        linked(&status, &quick),
        None,
        "a design made without a plan lesson stays as it was"
    );
    // "Przygotuj w studiu" opens the same design.
    let opened = e.post_json(&t, &open(&ls[1]), None).await;
    assert_eq!(opened["id"], inwokacja["id"]);
}

#[tokio::test]
async fn test_a_new_outline_approved_keeps_the_studio_designs() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("rl2").await;
    let pid = e.ready_programme(&t, &class_id, 3).await;
    let ls = lessons(&e.plan(&t, &pid).await);
    let design = e
        .post_json(&t, &format!("/api/studio/from-lesson/{}", id(&ls[0])), None)
        .await;
    e.drain().await;

    // "Utwórz ponownie" and approve: the lessons are made again.
    e.post_json(
        &t,
        &format!("/api/programmes/{pid}/regenerate-outline"),
        None,
    )
    .await;
    e.drain().await;
    e.post_json(&t, &format!("/api/programmes/{pid}/approve"), None)
        .await;
    e.drain().await;
    let again = lessons(&e.plan(&t, &pid).await);
    assert_ne!(again[0]["id"], ls[0]["id"], "new lessons");
    let first = again
        .iter()
        .find(|l| l["topic"] == ls[0]["topic"])
        .unwrap_or_else(|| panic!("the mock plans the same topics: {}", again[0]));
    let status = e
        .get_json(&t, &format!("/api/programmes/{pid}/studio"))
        .await;
    assert_eq!(
        linked(&status, &design),
        Some(first["id"].clone()),
        "{status}"
    );
}

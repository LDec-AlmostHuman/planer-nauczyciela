//! Phase 09: refs between materials and impacts of an edit (preview, stored on save, fix with
//! AI, dismiss).

mod common;

use axum::http::StatusCode;
use common::{d, env};
use serde_json::json;

#[tokio::test]
async fn test_refs_preview_save_fix_dismiss() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("i1").await;
    let url = e.ready_design(&t, &class_id).await;
    let sc = e.material(&t, &url, "scenario").await;
    assert_eq!(
        sc["content"]["steps"][0]["refs"],
        json!(["worksheet/tasks/1", "presentation/slides/1"])
    );
    let ws = e.material(&t, &url, "worksheet").await;
    let mut edited = ws["content"].clone();
    edited["tasks"][0]["instruction"] = json!("Przeczytaj rozwiązanie zadania o 1500 odbiorcach.");

    let preview = e
        .post_json(
            &t,
            &format!("{url}/impact-preview"),
            Some(json!({ "kind": "worksheet", "content": edited })),
        )
        .await;
    let linked = preview
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["target"]["kind"] == "presentation" && i["target"]["path"] == "/slides/1");
    assert_eq!(
        linked.map(|i| i["reason"].clone()),
        Some(json!("linked")),
        "{preview}"
    );
    assert_eq!(
        e.get_json(&t, &url).await["impacts"],
        json!([]),
        "preview saves nothing"
    );

    let (st, saved, _) = e
        .call(
            "PUT",
            &format!("{url}/materials/worksheet"),
            Some(&t),
            Some(json!({ "content": edited })),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        (
            saved["material"]["versions"].clone(),
            saved["material"]["edited"].clone()
        ),
        (json!(1), json!(true))
    );
    assert!(!saved["impacts"].as_array().unwrap().is_empty());
    let mut again = edited.clone();
    again["tasks"][2]["instruction"] = json!("Zadanie samodzielne o 1500 odbiorcach");
    e.put_json(
        &t,
        &format!("{url}/materials/worksheet"),
        json!({ "content": again }),
    )
    .await;
    let impacts = e.get_json(&t, &url).await["impacts"]
        .as_array()
        .unwrap()
        .clone();
    assert!(impacts.len() >= 2, "{impacts:?}");
    let first = impacts[0]["id"].as_str().unwrap().to_string();
    let second = impacts[1]["id"].as_str().unwrap().to_string();
    let target = impacts[0]["target"].clone();

    let v = e
        .post_json(&t, &format!("{url}/impacts/{first}/fix"), None)
        .await;
    assert_eq!(v["busy"], true, "{v}");
    e.drain().await;
    let fixed = e.material(&t, &url, target["kind"].as_str().unwrap()).await;
    let item = fixed["content"]
        .pointer(target["path"].as_str().unwrap())
        .unwrap()
        .to_string();
    assert!(item.contains("nowa wersja, demo"), "{item}");
    let v = e
        .post_json(&t, &format!("{url}/impacts/{second}/dismiss"), None)
        .await;
    assert!(
        !v["impacts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["id"] == first.as_str() || i["id"] == second.as_str())
    );
    assert_eq!(
        e.post_json(&t, &format!("{url}/impacts/{second}/dismiss"), None)
            .await["error"],
        "impact_missing"
    );
}

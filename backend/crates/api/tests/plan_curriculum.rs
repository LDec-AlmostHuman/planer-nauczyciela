//! Phase 10: requirement tags and the requirement map; podstawa import, update notifications,
//! approval (class version and changed texts) and visibility.

mod common;

use common::{d, env};
use serde_json::{Value, json};

fn podstawa(version: &str, reqs: Value) -> String {
    json!({ "subject": "polski", "school_type": "lo", "version": version, "title": "Podstawa (test)",
        "source_url": "https://example.org/podstawa-test", "published": "2026-06-01", "requirements": reqs })
    .to_string()
}

#[tokio::test]
async fn test_requirement_map_and_curriculum_updates() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("q1").await;
    let pid = e.ready_programme(&t, &class_id, 0).await;
    let ls = e.plan(&t, &pid).await["lessons"]
        .as_array()
        .unwrap()
        .clone();
    let first = ls[0]["id"].as_str().unwrap().to_string();

    let edit = |reqs: Value| json!({ "topic": ls[0]["topic"], "objectives": ls[0]["objectives"], "activities": ls[0]["activities"], "requirements": reqs });
    let bad = e
        .put_json(
            &t,
            &format!("/api/lessons/{first}"),
            edit(json!([{ "code": null, "text": "x", "stage": "teach" }])),
        )
        .await;
    assert_eq!(bad["error"], "invalid_lesson");
    let tags = json!([{ "code": "I.1", "text": "własne", "stage": "introduce" }, { "code": "I.2", "text": "drugie", "stage": "check" }]);
    let l = e
        .put_json(&t, &format!("/api/lessons/{first}"), edit(tags))
        .await;
    assert_eq!(l["requirements"][0]["code"], "I.1");

    assert_eq!(
        e.get_json(&t, "/api/curriculum/polski/lo").await,
        Value::Null
    );
    let n = api::podstawa::import(
        &e.owner,
        &podstawa(
            "v1",
            json!([{ "code": "I.1", "text": "Stary tekst" }, { "code": "I.2", "text": "B" }]),
        ),
    )
    .await
    .unwrap();
    assert_eq!(n, 0, "first version notifies nobody");
    assert_eq!(
        e.get_json(&t, "/api/curriculum/polski/lo").await["requirements"][0]["text"],
        "Stary tekst"
    );
    let map = e
        .get_json(&t, &format!("/api/programmes/{pid}/requirements"))
        .await;
    let item = map["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["code"] == "I.1")
        .unwrap()
        .clone();
    assert_eq!(
        (
            item["official"].clone(),
            item["text"].clone(),
            item["introduce"].clone()
        ),
        (json!(true), json!("Stary tekst"), json!([1]))
    );
    assert!(
        map["gaps"]
            .as_array()
            .unwrap()
            .iter()
            .any(|g| g["key"] == "I.1")
    );

    let v2 = podstawa(
        "v2",
        json!([{ "code": "I.1", "text": "Nowy tekst" }, { "code": "I.3", "text": "C" }]),
    );
    assert_eq!(api::podstawa::import(&e.owner, &v2).await.unwrap(), 1);
    // 2026-11-10: the same file again is a no-op (re-seeding); another text under v2 is refused.
    assert_eq!(api::podstawa::import(&e.owner, &v2).await.unwrap(), 0);
    let v2_other = podstawa("v2", json!([{ "code": "I.1", "text": "Inny tekst" }]));
    assert!(
        api::podstawa::import(&e.owner, &v2_other).await.is_err(),
        "same version, different text"
    );
    let ups = e.get_json(&t, "/api/curriculum/updates").await;
    let up = ups[0].clone();
    assert_eq!(
        (
            up["document"]["version"].clone(),
            up["affected"][0]["codes"].clone()
        ),
        (json!("v2"), json!(["I.1", "I.2"]))
    );
    assert_eq!(
        (
            up["diff"]["changed"][0]["new"].clone(),
            up["diff"]["removed"][0]["code"].clone()
        ),
        (json!("Nowy tekst"), json!("I.2"))
    );

    let (other, _) = e.polish_class("q2").await;
    assert_eq!(
        e.get_json(&other, "/api/curriculum/updates").await,
        json!([])
    );
    let uid = up["id"].as_str().unwrap();
    assert_eq!(
        e.post_json(
            &other,
            &format!("/api/curriculum/updates/{uid}/approve"),
            None
        )
        .await["error"],
        "not_found"
    );
    assert_eq!(
        e.post_json(&t, &format!("/api/curriculum/updates/{uid}/approve"), None)
            .await["ok"],
        true
    );
    assert_eq!(e.get_json(&t, "/api/curriculum/updates").await, json!([]));
    let class = e.get_json(&t, &format!("/api/classes/{class_id}")).await;
    assert_eq!(class["curriculum_version"], "v2");
    let ls = e.plan(&t, &pid).await["lessons"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(ls[0]["requirements"][0]["text"], "Nowy tekst");
}

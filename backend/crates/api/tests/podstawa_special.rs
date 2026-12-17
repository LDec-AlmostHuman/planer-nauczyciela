//! Phase 25 B7 (2026-12-12; the user: "Yes, as its own option"): the school type `spec_sp` -
//! szkoła podstawowa for pupils with a moderate or severe intellectual disability - on the real
//! files of Dz.U. 2026 poz. 378 Zał. 3: a class follows the zajęcia it names, or the whole text,
//! in every grade, and the ordinary primary school's documents stay apart.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use serde_json::{Value, json};

fn file(name: &str) -> String {
    let path = format!(
        "{}/../../../data/podstawa/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[tokio::test]
async fn test_a_special_primary_class_follows_its_zajecia_or_the_whole() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("spec1").await;
    for name in [
        "ksztalcenie-spec-sp-2026.json",
        "edukacja-spoleczna-spec-sp-2026.json",
        "wf-spec-sp-2026.json",
        "wf-iv-sp-2026.json",
    ] {
        assert_eq!(
            api::podstawa::import(&e.owner, &file(name)).await.unwrap(),
            0,
            "{name}"
        );
    }

    let codes = |doc: &Value| -> Vec<String> {
        doc["requirements"]
            .as_array()
            .unwrap_or_else(|| panic!("{doc}"))
            .iter()
            .map(|r| r["code"].as_str().unwrap().to_string())
            .collect()
    };
    let url = |s: &str, st: &str, g: u8| {
        format!("/api/curriculum/{s}/{st}?grade={g}&school_year=2026%2F2027")
    };
    // Every zajęcia without a list of its own, and any other subject: the whole, in any grade.
    for (s, g) in [("ksztalcenie_spec_sp", 1), ("etyka", 5), ("polski", 8)] {
        let c = codes(&e.get_json(&t, &url(s, "spec_sp", g)).await);
        assert_eq!(c.len(), 120, "{s}");
        assert!(c.contains(&"2.1.a".to_string()) && c.contains(&"D.9".to_string()));
    }
    // Its zajęcia: the area with porozumiewanie się, to be practised in all of them.
    let c = codes(
        &e.get_json(&t, &url("edukacja_spoleczna", "spec_sp", 2))
            .await,
    );
    assert!(
        c.iter().all(|c| c.starts_with("1.") || c.starts_with("3.")),
        "{c:?}"
    );
    assert!(c.contains(&"1.1".to_string()) && c.contains(&"3.3.l".to_string()));
    let special = codes(&e.get_json(&t, &url("wf", "spec_sp", 4)).await);
    assert!(special.contains(&"6.1".to_string()), "{special:?}");
    let ordinary = codes(&e.get_json(&t, &url("wf", "sp", 4)).await);
    assert_ne!(special, ordinary, "the ordinary school's WF is its own");

    // The form offers the school type, with its subjects that have a podstawa.
    let r = e.get_json(&t, "/api/reference").await;
    assert!(
        r["school_types"]
            .as_array()
            .unwrap()
            .contains(&json!("spec_sp"))
    );
    let list = r["podstawa_subjects"]["spec_sp"].as_array().unwrap();
    assert_eq!(list.len(), 3, "{list:?}");
    assert!(list.contains(&json!("ksztalcenie_spec_sp")), "{list:?}");

    // A class of it is saved, and its lesson takes a requirement's official wording.
    let mut c = e.get_json(&t, &format!("/api/classes/{class_id}")).await;
    c["school_type"] = json!("spec_sp");
    c["subject"] = json!("edukacja_spoleczna");
    c["grade"] = json!(6);
    let (st, saved, _) = e
        .call(
            "PUT",
            &format!("/api/classes/{class_id}"),
            Some(&t),
            Some(c),
        )
        .await;
    assert_eq!(
        (st, &saved["school_type"]),
        (StatusCode::OK, &json!("spec_sp"))
    );
    let pid = e.ready_programme(&t, &class_id, 0).await;
    let map = e
        .get_json(&t, &format!("/api/programmes/{pid}/requirements"))
        .await;
    // The plan's lessons carry its document's codes, in their official wording.
    let items = map["items"].as_array().unwrap();
    assert!(items.iter().any(|i| i["code"] == "3.1.a"), "{map}");
    assert!(items.iter().all(|i| i["official"] == json!(true)), "{map}");
}

#[tokio::test]
async fn test_only_its_own_documents_are_stored_under_it() {
    let e = env(d(2026, 10, 1)).await;
    let mut f: Value = serde_json::from_str(&file("wf-spec-sp-2026.json")).unwrap();
    for wrong in ["polski", "wf.iv", "edukacja_wczesnoszkolna"] {
        f["subject"] = json!(wrong);
        let refused = api::podstawa::import(&e.owner, &f.to_string()).await;
        assert!(refused.is_err(), "{wrong}");
    }
}

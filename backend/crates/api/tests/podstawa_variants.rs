//! Phase 25 stage 3b (2026-12-11): a subject whose podstawa has official variants - język obcy
//! nowożytny III.1, III.DJ, III.2.0, III.2; łaciński - follows its class's variant ("Wariant"):
//! the class page, the prompts and the update notices all find the variant's own document.

mod common;

use common::{d, env};
use serde_json::{Value, json};

fn language(variant: &str, version: &str, text: &str) -> String {
    json!({ "subject": format!("jezyk_obcy.{variant}"), "school_type": "lo", "version": version,
        "title": format!("Podstawa (test) - język obcy nowożytny {variant}"),
        "source_url": "https://example.org/jezyk-obcy", "published": "2024-07-01",
        "requirements": [{ "code": "I.1", "text": text }] })
    .to_string()
}

/// The class as the form sends it, with another subject and variant.
async fn set_subject(
    e: &common::Env,
    t: &str,
    class_id: &str,
    subject: &str,
    variant: Value,
) -> Value {
    let mut c = e.get_json(t, &format!("/api/classes/{class_id}")).await;
    c["subject"] = json!(subject);
    c["variant"] = variant;
    e.call("PUT", &format!("/api/classes/{class_id}"), Some(t), Some(c))
        .await
        .1
}

#[tokio::test]
async fn test_a_language_class_follows_its_variant() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("var1").await;
    for (v, text) in [
        ("iii1", "pierwszy, kontynuacja;"),
        ("iii20", "drugi od początku;"),
    ] {
        assert_eq!(
            api::podstawa::import(&e.owner, &language(v, "2024-09", text))
                .await
                .unwrap(),
            0
        );
    }
    // A variant of another subject, or one the subject does not have, is refused.
    let wrong = set_subject(&e, &t, &class_id, "polski", json!("iii20")).await;
    assert!(wrong.get("error").is_some(), "{wrong}");
    let wrong = set_subject(&e, &t, &class_id, "angielski", json!("od_podstaw")).await;
    assert!(wrong.get("error").is_some(), "{wrong}");
    let saved = set_subject(&e, &t, &class_id, "angielski", json!("iii20")).await;
    assert_eq!(saved["variant"], "iii20", "{saved}");

    // The class page asks with the class's variant; without one, the subject's first.
    let text = |doc: Value| doc["requirements"][0]["text"].clone();
    let url = "/api/curriculum/angielski/lo";
    assert_eq!(
        text(e.get_json(&t, &format!("{url}?variant=iii20")).await),
        "drugi od początku;"
    );
    assert_eq!(text(e.get_json(&t, url).await), "pierwszy, kontynuacja;");

    // The prompts: the class's own podstawa.
    let id = uuid::Uuid::parse_str(&class_id).unwrap();
    let mut tx = db::system_tx(&e.owner).await.unwrap();
    let class = db::classes::get(&mut tx, id).await.unwrap().unwrap();
    let list = api::podstawa::for_class(&mut tx, &(&class).into())
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(list[0].text, "drugi od początku;");

    // A new version of its variant reaches the class; one of another variant does not.
    e.ready_programme(&t, &class_id, 0).await;
    let other = language("iii1", "2025-09", "pierwszy, nowe brzmienie;");
    assert_eq!(api::podstawa::import(&e.owner, &other).await.unwrap(), 0);
    let own = language("iii20", "2025-09", "drugi od początku, nowe brzmienie;");
    assert_eq!(api::podstawa::import(&e.owner, &own).await.unwrap(), 1);
}

/// Stage 3c (2026-12-11): branżowa szkoła II stopnia names variants of its own (III.BS2.1,
/// III.BS2.2, III.BS2.0); a document is stored only under its school type's variants.
#[tokio::test]
async fn test_branzowa_ii_has_variants_of_its_own() {
    let e = env(d(2026, 10, 1)).await;
    let (t, _) = e.polish_class("var2").await;
    let doc = |subject: &str, school_type: &str, text: &str| {
        json!({ "subject": subject, "school_type": school_type, "version": "2024-09",
            "title": "Podstawa (test) - branżowa II", "source_url": "https://example.org/bs2",
            "published": "2024-07-01", "requirements": [{ "code": "I.1", "text": text }] })
        .to_string()
    };
    for (subject, school_type) in [
        ("jezyk_obcy.bs21", "lo"),
        ("jezyk_obcy.iii1", "bs2"),
        ("angielski", "bs2"),
    ] {
        let refused = api::podstawa::import(&e.owner, &doc(subject, school_type, "x;")).await;
        assert!(refused.is_err(), "{subject} {school_type}");
    }
    for (v, text) in [("bs21", "pierwszy w SP;"), ("bs22", "drugi w SP;")] {
        let file = doc(&format!("jezyk_obcy.{v}"), "bs2", text);
        assert_eq!(api::podstawa::import(&e.owner, &file).await.unwrap(), 0);
    }
    let text = |doc: Value| doc["requirements"][0]["text"].clone();
    let url = "/api/curriculum/niemiecki/bs2";
    assert_eq!(
        text(e.get_json(&t, &format!("{url}?variant=bs22")).await),
        "drugi w SP;"
    );
    // No variant, or one of liceum's: branżowa II's first.
    assert_eq!(text(e.get_json(&t, url).await), "pierwszy w SP;");
    assert_eq!(
        text(e.get_json(&t, &format!("{url}?variant=iii20")).await),
        "pierwszy w SP;"
    );
    // The reference lists each school type's own variants.
    let r = e.get_json(&t, "/api/reference").await;
    assert_eq!(
        r["variants"]["bs2"]["angielski"],
        json!(["bs21", "bs22", "bs20"])
    );
    assert_eq!(
        r["variants"]["lo"]["lacinski"],
        json!(["od_podstaw", "kontynuacja"])
    );
    assert!(r["variants"]["bs2"].get("lacinski").is_none());
    // Stage 3d: the subjects with a podstawa loaded, per school type - a language variant's
    // document counts for every language, in the catalog's order.
    let bs2 = &r["podstawa_subjects"]["bs2"];
    assert_eq!(bs2[0], "angielski", "{bs2}");
    assert!(bs2.as_array().unwrap().contains(&json!("wloski")));
    assert!(!bs2.as_array().unwrap().contains(&json!("polski")));
    // A school type without a document loaded is not listed.
    assert!(
        r["podstawa_subjects"].get("sp").is_none(),
        "{}",
        r["podstawa_subjects"]
    );
}

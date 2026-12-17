//! Phase 25 stage 4d (2026-12-12): "Przenieś na nowy rok szkolny" keeps a class's grade for the
//! next year's pupils, so a primary class may cross from the old text (2017/356) to the new one
//! (2026/378): class V of 2026/2027 follows the old text, class V of 2027/2028 the new. The copy
//! then follows the new text's newest version, a language class the new text's level for its old
//! variant, and its lessons come without the old requirements, whose codes name other
//! requirements in the new text; the old text's update notices stay with the old class.

mod common;

use common::plan::lessons;
use common::{d, env};
use serde_json::{Value, json};
use uuid::Uuid;

fn doc(subject: &str, school_type: &str, version: &str, text: &str) -> String {
    json!({ "subject": subject, "school_type": school_type, "version": version,
        "title": format!("Podstawa (test) - {subject} {school_type}"),
        "source_url": "https://example.org/sp", "published": "2026-03-20",
        "requirements": [{ "code": "1.1", "text": text }] })
    .to_string()
}

/// The class as the form sends it, made a primary class of `grade`.
async fn primary(
    e: &common::Env,
    t: &str,
    class_id: &str,
    subject: &str,
    grade: u8,
    variant: Option<&str>,
) -> Value {
    let mut c = e.get_json(t, &format!("/api/classes/{class_id}")).await;
    c["school_type"] = json!("sp");
    c["subject"] = json!(subject);
    c["grade"] = json!(grade);
    c["variant"] = json!(variant);
    let (_, saved, _) = e
        .call("PUT", &format!("/api/classes/{class_id}"), Some(t), Some(c))
        .await;
    assert_eq!(saved["grade"], json!(grade), "{saved}");
    saved
}

/// Tag every lesson of a plan with code 1.1.
async fn tag(e: &common::Env, programme: &str) {
    let tags = json!([{ "code": "1.1", "text": "z lekcji;", "stage": "introduce" }]);
    sqlx::query("UPDATE lessons SET requirements = $2 WHERE programme_id = $1")
        .bind(Uuid::parse_str(programme).unwrap())
        .bind(tags)
        .execute(&e.owner)
        .await
        .unwrap();
}

/// The map's item for code 1.1: its text and whether the class's podstawa has the code.
async fn mapped(e: &common::Env, t: &str, programme: &str) -> (Value, Value) {
    let map = e
        .get_json(t, &format!("/api/programmes/{programme}/requirements"))
        .await;
    let item = map["items"]
        .as_array()
        .and_then(|l| l.iter().find(|i| i["code"] == "1.1"))
        .unwrap_or_else(|| panic!("{map}"));
    (item["text"].clone(), item["official"].clone())
}

async fn move_on(e: &common::Env, t: &str, class_id: &str) -> Value {
    let new = e
        .post_json(t, &format!("/api/classes/{class_id}/next-year"), None)
        .await;
    assert_eq!(new["school_year"], "2027/2028", "{new}");
    new
}

#[tokio::test]
async fn test_a_class_copied_to_the_new_text_leaves_the_old_requirements_behind() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("cy1").await;
    for (school_type, version, text) in
        [("sp_2017", "2024-09", "stara;"), ("sp", "2026-09", "nowa;")]
    {
        let file = doc("polski.iv-vi", school_type, version, text);
        assert_eq!(api::podstawa::import(&e.owner, &file).await.unwrap(), 0);
    }
    primary(&e, &t, &class_id, "polski", 5, None).await;
    let pid = e.ready_programme(&t, &class_id, 0).await;
    tag(&e, &pid).await;
    sqlx::query("UPDATE classes SET curriculum_version = '2024-09' WHERE id = $1")
        .bind(Uuid::parse_str(&class_id).unwrap())
        .execute(&e.owner)
        .await
        .unwrap();
    // A new version of the old text: a notice for the class.
    let v2 = doc("polski.iv-vi", "sp_2017", "2025-03", "stara, poprawiona;");
    assert_eq!(api::podstawa::import(&e.owner, &v2).await.unwrap(), 1);
    assert_eq!(mapped(&e, &t, &pid).await, (json!("stara;"), json!(true)));

    let new = move_on(&e, &t, &class_id).await;
    let nid = new["id"].as_str().unwrap().to_string();
    assert_eq!(
        (&new["grade"], &new["curriculum_version"]),
        (&json!(5), &Value::Null),
        "{new}"
    );
    let np = e
        .get_json(&t, &format!("/api/classes/{nid}/programme"))
        .await;
    let npid = np["id"].as_str().unwrap().to_string();
    let nls = lessons(&e.plan(&t, &npid).await);
    assert!(!nls.is_empty());
    assert!(
        nls.iter().all(|l| l["requirements"] == json!([])),
        "the old codes stay behind: {}",
        nls[0]
    );
    let ups = e.get_json(&t, "/api/curriculum/updates").await;
    let for_class = |c: &str| {
        ups.as_array()
            .unwrap()
            .iter()
            .filter(|u| u["class_id"] == c)
            .count()
    };
    assert_eq!((for_class(&class_id), for_class(&nid)), (1, 0), "{ups}");
    // Tagged anew, the copy reads the new text.
    tag(&e, &npid).await;
    assert_eq!(mapped(&e, &t, &npid).await, (json!("nowa;"), json!(true)));

    // The old class keeps its tags, version and notice.
    let old = e.get_json(&t, &format!("/api/classes/{class_id}")).await;
    assert_eq!(old["curriculum_version"], "2024-09");
    let ols = lessons(&e.plan(&t, &pid).await);
    assert_eq!(ols[0]["requirements"][0]["code"], "1.1", "{}", ols[0]);
    assert_eq!(mapped(&e, &t, &pid).await, (json!("stara;"), json!(true)));
}

#[tokio::test]
async fn test_a_class_on_the_same_text_keeps_its_requirements_and_version() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("cy2").await;
    let file = doc("polski.iv-vi", "sp", "2026-09", "nowa;");
    assert_eq!(api::podstawa::import(&e.owner, &file).await.unwrap(), 0);
    primary(&e, &t, &class_id, "polski", 4, None).await;
    let pid = e.ready_programme(&t, &class_id, 0).await;
    tag(&e, &pid).await;
    sqlx::query("UPDATE classes SET curriculum_version = '2026-09' WHERE id = $1")
        .bind(Uuid::parse_str(&class_id).unwrap())
        .execute(&e.owner)
        .await
        .unwrap();
    let new = move_on(&e, &t, &class_id).await;
    assert_eq!(new["curriculum_version"], "2026-09", "{new}");
    let nid = new["id"].as_str().unwrap();
    let np = e
        .get_json(&t, &format!("/api/classes/{nid}/programme"))
        .await;
    let nls = lessons(&e.plan(&t, np["id"].as_str().unwrap()).await);
    assert_eq!(nls[0]["requirements"][0]["code"], "1.1", "{}", nls[0]);
}

#[tokio::test]
async fn test_a_language_class_takes_the_new_texts_level_and_edb_kształcenie_obronne() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("cy3").await;
    primary(&e, &t, &class_id, "angielski", 5, Some("ii1dj")).await;
    let new = move_on(&e, &t, &class_id).await;
    assert_eq!(new["variant"], "a2", "{new}");
    // The move dialog tells it from the reference, as the backend maps it.
    let r = e.get_json(&t, "/api/reference").await;
    assert_eq!(
        (
            &r["new_text_levels"]["ii1dj"],
            &r["new_text_levels"]["ii2dj"]
        ),
        (&json!("a2"), &json!("a1p")),
        "{}",
        r["new_text_levels"]
    );

    // 2026/958: class VIII follows kształcenie obronne from 2027/2028, in place of EDB.
    for (subject, school_type, text) in [
        ("edb", "sp_2017", "edb;"),
        ("ksztalcenie_obronne", "sp", "obronne;"),
    ] {
        let file = doc(subject, school_type, "2026-09", text);
        assert_eq!(api::podstawa::import(&e.owner, &file).await.unwrap(), 0);
    }
    let (t, edb) = e.polish_class("cy4").await;
    primary(&e, &t, &edb, "edb", 8, None).await;
    let pid = e.ready_programme(&t, &edb, 0).await;
    tag(&e, &pid).await;
    assert_eq!(mapped(&e, &t, &pid).await, (json!("edb;"), json!(true)));
    let new = move_on(&e, &t, &edb).await;
    assert_eq!(new["subject"], "edb", "the class keeps its subject");
    let nid = new["id"].as_str().unwrap();
    let np = e
        .get_json(&t, &format!("/api/classes/{nid}/programme"))
        .await;
    let npid = np["id"].as_str().unwrap().to_string();
    tag(&e, &npid).await;
    assert_eq!(
        mapped(&e, &t, &npid).await,
        (json!("obronne;"), json!(true))
    );
    // A new version of kształcenie obronne reaches the EDB class of 2027/2028 only.
    let v2 = doc("ksztalcenie_obronne", "sp", "2027-03", "obronne, nowe;");
    assert_eq!(api::podstawa::import(&e.owner, &v2).await.unwrap(), 1);
}

//! Phase 25 stage 4a (2026-12-11): szkoła podstawowa follows two texts until 2030 - the new one
//! (2026/378, school type `sp`) from 2026/2027 in classes I and IV and a class more each year,
//! the old one (`sp_2017`) in the rest - and the new text splits some subjects by class band. A
//! class finds the document of its grade and school year: the class page, the prompts and the
//! update notices alike (`catalog::primary`).

mod common;

use common::{d, env};
use serde_json::{Value, json};

fn doc(subject: &str, school_type: &str, version: &str, text: &str) -> String {
    json!({ "subject": subject, "school_type": school_type, "version": version,
        "title": format!("Podstawa (test) - {subject} {school_type}"),
        "source_url": "https://example.org/sp", "published": "2026-03-20",
        "requirements": [{ "code": "1.1", "text": text }] })
    .to_string()
}

/// The class as the form sends it, made a primary class of `grade`.
async fn primary(e: &common::Env, t: &str, class_id: &str, subject: &str, grade: u8) -> Value {
    let mut c = e.get_json(t, &format!("/api/classes/{class_id}")).await;
    c["school_type"] = json!("sp");
    c["subject"] = json!(subject);
    c["grade"] = json!(grade);
    c["variant"] = Value::Null;
    e.call("PUT", &format!("/api/classes/{class_id}"), Some(t), Some(c))
        .await
        .1
}

#[tokio::test]
async fn test_a_primary_class_follows_the_text_of_its_grade_and_year() {
    let e = env(d(2026, 10, 1)).await;
    let (t4, class4) = e.polish_class("sp1").await;
    let (t5, class5) = e.polish_class("sp2").await;
    // A band's document only under its band, and the old text is a school type of its own
    // (stage 4c: with bands of its own - historia IV and V–VIII).
    for (subject, school_type) in [
        ("polski", "sp"),
        ("polski.iv-vi", "lo"),
        ("polski", "sp_2017"),
        ("historia.iv-vi", "sp_2017"),
        ("polski", "sp_dor"),
    ] {
        let refused =
            api::podstawa::import(&e.owner, &doc(subject, school_type, "2026-09", "x;")).await;
        assert!(refused.is_err(), "{subject} {school_type}");
    }
    for (subject, school_type, text) in [
        ("polski.iv-vi", "sp", "nowa, klasy IV–VI;"),
        ("polski.vii-viii", "sp", "nowa, klasy VII i VIII;"),
        ("polski.iv-vi", "sp_2017", "stara, klasy IV–VI;"),
        ("polski.vii-viii", "sp_2017", "stara, klasy VII i VIII;"),
    ] {
        let file = doc(subject, school_type, "2026-09", text);
        assert_eq!(api::podstawa::import(&e.owner, &file).await.unwrap(), 0);
    }
    let saved = primary(&e, &t4, &class4, "polski", 4).await;
    assert_eq!(saved["grade"], 4, "{saved}");
    let saved = primary(&e, &t5, &class5, "polski", 5).await;
    assert_eq!(saved["grade"], 5, "{saved}");

    // The class page asks with its grade and school year.
    let text = |doc: Value| doc["requirements"][0]["text"].clone();
    let url = |g: u8, y: &str| format!("/api/curriculum/polski/sp?grade={g}&school_year={y}");
    assert_eq!(
        text(e.get_json(&t4, &url(4, "2026%2F2027")).await),
        "nowa, klasy IV–VI;"
    );
    assert_eq!(
        text(e.get_json(&t4, &url(5, "2026%2F2027")).await),
        "stara, klasy IV–VI;"
    );
    assert_eq!(
        text(e.get_json(&t4, &url(7, "2029%2F2030")).await),
        "nowa, klasy VII i VIII;"
    );
    assert_eq!(
        text(e.get_json(&t4, &url(7, "2028%2F2029")).await),
        "stara, klasy VII i VIII;"
    );

    // The prompts: each class its own.
    let mut tx = db::system_tx(&e.owner).await.unwrap();
    for (id, want) in [
        (&class4, "nowa, klasy IV–VI;"),
        (&class5, "stara, klasy IV–VI;"),
    ] {
        let id = uuid::Uuid::parse_str(id).unwrap();
        let class = db::classes::get(&mut tx, id).await.unwrap().unwrap();
        let list = api::podstawa::for_class(&mut tx, &(&class).into())
            .await
            .unwrap();
        assert_eq!(list[0].text, want);
    }
    tx.commit().await.unwrap();

    // A new version of a text reaches only the classes that follow it.
    e.ready_programme(&t4, &class4, 0).await;
    e.ready_programme(&t5, &class5, 0).await;
    let other_band = doc("polski.vii-viii", "sp", "2026-10", "nowa VII–VIII, zmiana;");
    assert_eq!(
        api::podstawa::import(&e.owner, &other_band).await.unwrap(),
        0
    );
    let new = doc("polski.iv-vi", "sp", "2026-10", "nowa IV–VI, zmiana;");
    assert_eq!(api::podstawa::import(&e.owner, &new).await.unwrap(), 1);
    let old = doc("polski.iv-vi", "sp_2017", "2026-10", "stara, zmiana;");
    assert_eq!(api::podstawa::import(&e.owner, &old).await.unwrap(), 1);
}

#[tokio::test]
async fn test_a_primary_language_class_picks_a_level_of_its_text() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("sp3").await;
    primary(&e, &t, &class_id, "angielski", 4).await;
    let mut c = e.get_json(&t, &format!("/api/classes/{class_id}")).await;
    // Liceum's variant is not one of the new primary text's levels.
    c["variant"] = json!("iii1");
    let wrong = e
        .call(
            "PUT",
            &format!("/api/classes/{class_id}"),
            Some(&t),
            Some(c.clone()),
        )
        .await
        .1;
    assert!(wrong.get("error").is_some(), "{wrong}");
    c["variant"] = json!("b1");
    let saved = e
        .call(
            "PUT",
            &format!("/api/classes/{class_id}"),
            Some(&t),
            Some(c.clone()),
        )
        .await
        .1;
    assert_eq!(saved["variant"], "b1", "{saved}");
    // Class V this year follows the old text, whose variants are not levels (stage 4c).
    c["grade"] = json!(5);
    let wrong = e
        .call(
            "PUT",
            &format!("/api/classes/{class_id}"),
            Some(&t),
            Some(c.clone()),
        )
        .await
        .1;
    assert!(wrong.get("error").is_some(), "{wrong}");
    c["variant"] = json!("ii1dj");
    let saved = e
        .call(
            "PUT",
            &format!("/api/classes/{class_id}"),
            Some(&t),
            Some(c),
        )
        .await
        .1;
    assert_eq!(saved["variant"], "ii1dj", "{saved}");
    let file = doc("jezyk_obcy.ii1dj", "sp_2017", "2026-09", "wariant II.1.DJ;");
    assert_eq!(api::podstawa::import(&e.owner, &file).await.unwrap(), 0);
    let old = "/api/curriculum/angielski/sp?grade=5&school_year=2026%2F2027&variant=ii1dj";
    assert_eq!(
        e.get_json(&t, old).await["requirements"][0]["text"],
        "wariant II.1.DJ;"
    );

    for (level, text) in [("a2", "poziom A2;"), ("b1", "poziom B1;")] {
        let file = doc(&format!("jezyk_obcy.{level}"), "sp", "2026-09", text);
        assert_eq!(api::podstawa::import(&e.owner, &file).await.unwrap(), 0);
    }
    let text = |doc: Value| doc["requirements"][0]["text"].clone();
    let url = "/api/curriculum/angielski/sp?grade=4&school_year=2026%2F2027";
    assert_eq!(
        text(e.get_json(&t, &format!("{url}&variant=b1")).await),
        "poziom B1;"
    );
    assert_eq!(text(e.get_json(&t, url).await), "poziom A2;");

    // The reference: the rule as a table, the levels under the new text, and a primary
    // document counting for both primary class school types.
    let r = e.get_json(&t, "/api/reference").await;
    assert_eq!(r["new_text_from"]["sp"]["*"][3], 2026);
    assert_eq!(r["new_text_from"]["sp"]["*"][4], 2027);
    assert_eq!(r["new_text_from"]["sp"]["ksztalcenie_obronne"][7], 2027);
    assert_eq!(
        r["variants"]["sp"]["angielski"],
        json!(["a2", "b1", "a1", "a1p"])
    );
    for school_type in ["sp", "sp_dor"] {
        let list = &r["podstawa_subjects"][school_type];
        assert_eq!(list[0], "angielski", "{school_type} {list}");
    }
}

/// Stage 4b (2026-12-11): classes I-III of the new text follow edukacja wczesnoszkolna - its
/// area's own document for a subject taught on its own there, the whole of it for any other
/// subject - and choose no variant.
#[tokio::test]
async fn test_classes_one_to_three_follow_edukacja_wczesnoszkolna() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("sp4").await;
    for (subject, school_type) in [
        ("wf.i-iii", "lo"),
        ("polski.i-iii", "sp"),
        ("polski.i-iii", "sp_2017"),
    ] {
        let refused =
            api::podstawa::import(&e.owner, &doc(subject, school_type, "2026-09", "x;")).await;
        assert!(refused.is_err(), "{subject} {school_type}");
    }
    for (subject, text) in [
        ("edukacja_wczesnoszkolna", "edukacja wczesnoszkolna,"),
        ("jezyk_obcy.i-iii", "język obcy, klasy I–III,"),
        ("wf.i-iii", "WF, klasy I–III,"),
    ] {
        let file = doc(subject, "sp", "2026-09", text);
        assert_eq!(api::podstawa::import(&e.owner, &file).await.unwrap(), 0);
    }
    let text = |doc: Value| doc["requirements"][0]["text"].clone();
    let url = |s: &str, g: u8, y: &str| format!("/api/curriculum/{s}/sp?grade={g}&school_year={y}");
    for (subject, grade, year, want) in [
        ("polski", 1, "2026%2F2027", "edukacja wczesnoszkolna,"),
        (
            "edukacja_wczesnoszkolna",
            2,
            "2027%2F2028",
            "edukacja wczesnoszkolna,",
        ),
        ("angielski", 2, "2027%2F2028", "język obcy, klasy I–III,"),
        ("wf", 1, "2026%2F2027", "WF, klasy I–III,"),
    ] {
        let got = text(e.get_json(&t, &url(subject, grade, year)).await);
        assert_eq!(got, want, "{subject} {grade} {year}");
    }

    // No level in classes I-III, though the new text's class IV has them.
    primary(&e, &t, &class_id, "angielski", 1).await;
    let mut c = e.get_json(&t, &format!("/api/classes/{class_id}")).await;
    c["variant"] = json!("b1");
    let path = format!("/api/classes/{class_id}");
    let wrong = e.call("PUT", &path, Some(&t), Some(c)).await.1;
    assert!(wrong.get("error").is_some(), "{wrong}");

    // A class of any subject in classes I-III hears of a new edukacja wczesnoszkolna; a new
    // version of an area it does not follow passes it by.
    primary(&e, &t, &class_id, "matematyka", 1).await;
    e.ready_programme(&t, &class_id, 0).await;
    let wf = doc("wf.i-iii", "sp", "2026-10", "WF, zmiana,");
    assert_eq!(api::podstawa::import(&e.owner, &wf).await.unwrap(), 0);
    let ew = doc(
        "edukacja_wczesnoszkolna",
        "sp",
        "2026-10",
        "edukacja wczesnoszkolna, zmiana,",
    );
    assert_eq!(api::podstawa::import(&e.owner, &ew).await.unwrap(), 1);

    // The form: which classes choose no variant, and edukacja wczesnoszkolna among the
    // subjects with a podstawa.
    let r = e.get_json(&t, "/api/reference").await;
    assert_eq!(r["early_grades"]["sp"], json!([1, 3]));
    assert_eq!(r["early_grades"]["sp_2017"], json!([1, 3]));
    let list = r["podstawa_subjects"]["sp"].as_array().unwrap();
    assert!(list.contains(&json!("edukacja_wczesnoszkolna")), "{list:?}");
    assert!(list.contains(&json!("wf")), "{list:?}");
}

/// Stage 4c (2026-12-11): classes II and III follow the old edukacja wczesnoszkolna this year,
/// class I the new one - and an area taught on its own its own document of the old text.
#[tokio::test]
async fn test_classes_two_and_three_follow_the_old_edukacja_wczesnoszkolna() {
    let e = env(d(2026, 10, 1)).await;
    let (t, _) = e.polish_class("sp5").await;
    for (subject, school_type, text) in [
        (
            "edukacja_wczesnoszkolna",
            "sp",
            "nowa edukacja wczesnoszkolna,",
        ),
        (
            "edukacja_wczesnoszkolna",
            "sp_2017",
            "stara edukacja wczesnoszkolna;",
        ),
        ("etyka.i-iii", "sp_2017", "stara etyka, klasy I–III;"),
        ("technika", "sp_2017", "technika;"),
    ] {
        let file = doc(subject, school_type, "2026-09", text);
        assert_eq!(api::podstawa::import(&e.owner, &file).await.unwrap(), 0);
    }
    let text = |doc: Value| doc["requirements"][0]["text"].clone();
    let url = |s: &str, g: u8, y: &str| format!("/api/curriculum/{s}/sp?grade={g}&school_year={y}");
    for (subject, grade, year, want) in [
        ("polski", 1, "2026%2F2027", "nowa edukacja wczesnoszkolna,"),
        ("polski", 2, "2026%2F2027", "stara edukacja wczesnoszkolna;"),
        (
            "matematyka",
            3,
            "2027%2F2028",
            "stara edukacja wczesnoszkolna;",
        ),
        ("etyka", 3, "2026%2F2027", "stara etyka, klasy I–III;"),
        ("technika", 6, "2026%2F2027", "technika;"),
    ] {
        let got = text(e.get_json(&t, &url(subject, grade, year)).await);
        assert_eq!(got, want, "{subject} {grade} {year}");
    }
    let r = e.get_json(&t, "/api/reference").await;
    let list = r["podstawa_subjects"]["sp"].as_array().unwrap();
    assert!(list.contains(&json!("technika")), "{list:?}");
}

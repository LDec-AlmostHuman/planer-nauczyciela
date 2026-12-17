//! Phase 25 (2026-12-11): the general-education podstawa from the official Dziennik Ustaw text -
//! język polski for liceum and technikum (Dz.U. 2018 poz. 467, annex 1 as replaced by Dz.U. 2024
//! poz. 1019), built by `materials/build/podstawa_build.py`. One file serves three school types;
//! the zakres rozszerzony codes carry `ZR `; an invented demo version never outranks it.

mod common;

use common::{d, env};
use serde_json::{Value, json};

const FILE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../data/podstawa/polski-lo-technikum-2024.json"
);

fn is_code(code: &str) -> bool {
    let rest = code.strip_prefix("ZR ").unwrap_or(code);
    let parts: Vec<&str> = rest.split('.').collect();
    (2..=3).contains(&parts.len())
        && !parts[0].is_empty()
        && parts[0].chars().all(|c| "IVX".contains(c))
        && parts[1..].iter().all(|p| p.parse::<u8>().is_ok())
}

#[test]
fn test_polski_file_is_word_for_word_shaped() {
    let file: Value = serde_json::from_str(&std::fs::read_to_string(FILE).unwrap()).unwrap();
    assert_eq!(file["subject"], "polski");
    assert_eq!(file["school_type"], "lo");
    assert_eq!(file["also_school_types"], json!(["lo_dor", "technikum"]));
    let reqs = file["requirements"].as_array().unwrap();
    let extended = reqs
        .iter()
        .filter(|r| r["code"].as_str().unwrap().starts_with("ZR "))
        .count();
    assert_eq!((reqs.len(), extended), (110, 35));
    for r in reqs {
        let code = r["code"].as_str().unwrap();
        let text = r["text"].as_str().unwrap();
        assert!(is_code(code), "code {code}");
        assert!(
            text.ends_with(';') || text.ends_with('.'),
            "{code} ends mid-sentence"
        );
        assert!(
            !text.contains("Dziennik Ustaw") && !text.contains("  "),
            "{code}: page header or double space"
        );
    }
    // Spot checks against the PDF (Dz.U. 2024 poz. 1019, pages 32 and 37).
    let text = |code: &str| {
        reqs.iter().find(|r| r["code"] == code).unwrap()["text"]
            .as_str()
            .unwrap()
            .to_string()
    };
    assert_eq!(
        text("ZR I.1.1"),
        "odczytuje tekst w jego warstwie semantycznej i semiotycznej;"
    );
    assert_eq!(
        text("ZR III.2"),
        "tworzy spójne wypowiedzi w następujących formach: esej, interpretacja porównawcza, reportaż, felieton."
    );
}

fn demo_version() -> String {
    json!({
        "subject": "polski", "school_type": "lo", "version": "demo-2026",
        "title": "Podstawa programowa - język polski, liceum (WERSJA DEMONSTRACYJNA, fikcyjna, demo-2026)",
        "source_url": "https://example.org/demo", "published": "2026-06-01",
        "requirements": [{ "code": "I.1.3", "text": "Rozpoznaje środki stylistyczne." }]
    })
    .to_string()
}

#[tokio::test]
async fn test_polski_loads_for_three_school_types_and_outranks_a_demo_version() {
    let e = env(d(2026, 10, 1)).await;
    let (t, _) = e.polish_class("pg1").await;
    // A demo database already holds an invented, newer-dated version.
    api::podstawa::import(&e.owner, &demo_version())
        .await
        .unwrap();
    let text = std::fs::read_to_string(FILE).unwrap();
    // The official text is not "an update" of the invented one: no class is notified.
    assert_eq!(api::podstawa::import(&e.owner, &text).await.unwrap(), 0);
    assert_eq!(api::podstawa::import(&e.owner, &text).await.unwrap(), 0);
    for school_type in ["lo", "lo_dor", "technikum"] {
        let doc = e
            .get_json(&t, &format!("/api/curriculum/polski/{school_type}"))
            .await;
        assert_eq!(doc["version"], "2024-09", "{school_type}");
        assert_eq!(doc["requirements"].as_array().unwrap().len(), 110);
    }
    // A class that follows the demo version still gets it.
    let demo = e
        .get_json(&t, "/api/curriculum/polski/lo?version=demo-2026")
        .await;
    assert_eq!(demo["version"], "demo-2026");
    let updates = e.get_json(&t, "/api/curriculum/updates").await;
    assert_eq!(updates.as_array().map(Vec::len), Some(0));
}

/// Phase 25 (the prompt budget): headings converted after a document was loaded reach it on the
/// next import without touching its requirements; a plan lesson's dział gives the codes its
/// narrowed list shows first - the lesson's own, then the dział's, each once.
#[tokio::test]
async fn test_headings_reach_a_loaded_document_and_a_lessons_dzial_gives_its_codes() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("pg2").await;
    let full: Value = serde_json::from_str(&std::fs::read_to_string(FILE).unwrap()).unwrap();
    let mut bare = full.clone();
    bare.as_object_mut().unwrap().remove("sections");
    api::podstawa::import(&e.owner, &bare.to_string())
        .await
        .unwrap();
    let target = api::podstawa::Target {
        subject: "polski",
        school_type: "lo",
        version: Some("2024-09"),
        qualification: None,
        extended: false,
        variant: None,
        grade: 1,
        school_year: "2026/2027",
        dzialy: &[],
    };
    let mut tx = db::system_tx(&e.owner).await.unwrap();
    assert!(
        api::podstawa::class_podstawa(&mut tx, &target)
            .await
            .unwrap()
            .1
            .is_empty()
    );
    tx.commit().await.unwrap();
    assert_eq!(
        api::podstawa::import(&e.owner, &full.to_string())
            .await
            .unwrap(),
        0
    );
    let mut tx = db::system_tx(&e.owner).await.unwrap();
    let sections = api::podstawa::class_podstawa(&mut tx, &target)
        .await
        .unwrap()
        .1;
    tx.commit().await.unwrap();
    assert_eq!(sections.len(), 12);
    assert_eq!(
        (sections[1].code.as_str(), sections[1].title.as_str()),
        ("I.1", "Czytanie utworów literackich")
    );
    let doc = e.get_json(&t, "/api/curriculum/polski/lo").await;
    assert_eq!(doc["requirements"].as_array().unwrap().len(), 110);
    assert_eq!(doc["sections"].as_array().map(Vec::len), Some(12));

    let pid = e.ready_programme(&t, &class_id, 0).await;
    let plan = e.plan(&t, &pid).await;
    let lessons = common::plan::lessons(&plan);
    let codes_of = |l: &Value| -> Vec<String> {
        l["requirements"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|r| r["code"].as_str().map(str::to_string))
            .collect()
    };
    let first = lessons
        .iter()
        .find(|l| !codes_of(l).is_empty())
        .expect("a tagged lesson");
    let unit = first["unit_index"].as_i64();
    let mut expected = codes_of(first);
    for l in lessons.iter().filter(|l| l["unit_index"].as_i64() == unit) {
        for c in codes_of(l) {
            if !expected.contains(&c) {
                expected.push(c);
            }
        }
    }
    let lesson_id: uuid::Uuid = common::plan::id(first).parse().unwrap();
    let mut tx = db::system_tx(&e.owner).await.unwrap();
    let (own, got) = api::podstawa::lesson_codes(&mut tx, lesson_id)
        .await
        .unwrap();
    assert_eq!(own, codes_of(first));
    assert_eq!(got, expected);
    assert_eq!(
        &got[..codes_of(first).len()],
        &codes_of(first)[..],
        "the lesson's own first"
    );
}

/// Phase 25 (2026-12-11): biologia's zakres rozszerzony is a list of its own that restates the
/// basic one, under działy of its own - an extended class follows that list alone, with its
/// headings; a basic class never sees them.
#[tokio::test]
async fn test_a_standalone_zakres_rozszerzony_replaces_the_basic_list() {
    let e = env(d(2026, 10, 1)).await;
    let file = json!({
        "subject": "biologia", "school_type": "lo", "version": "2024-09",
        "title": "Podstawa programowa - biologia (test)", "source_url": "https://dziennikustaw.gov.pl/",
        "published": "2024-07-10", "extended_standalone": true,
        "sections": [
            {"code": "I", "title": "Chemizm życia"}, {"code": "I.1", "title": "Składniki nieorganiczne"},
            {"code": "ZR I", "title": "Chemizm życia"}, {"code": "ZR I.1", "title": "Składniki nieorganiczne"},
            {"code": "ZR II", "title": "Metabolizm"}
        ],
        "requirements": [
            {"code": "I.1.1", "text": "przedstawia znaczenie biologiczne makroelementów;"},
            {"code": "ZR I.1.1", "text": "przedstawia znaczenie biologiczne makroelementów, w tym pierwiastków biogennych;"},
            {"code": "ZR II.1", "text": "wyjaśnia, czym jest metabolizm;"}
        ]
    });
    api::podstawa::import(&e.owner, &file.to_string())
        .await
        .unwrap();
    let mut target = api::podstawa::Target {
        subject: "biologia",
        school_type: "lo",
        version: None,
        qualification: None,
        extended: true,
        variant: None,
        grade: 1,
        school_year: "2026/2027",
        dzialy: &[],
    };
    let mut tx = db::system_tx(&e.owner).await.unwrap();
    let (list, sections) = api::podstawa::class_podstawa(&mut tx, &target)
        .await
        .unwrap();
    let codes: Vec<&str> = list.iter().map(|r| r.code.as_str()).collect();
    let heads: Vec<&str> = sections.iter().map(|s| s.code.as_str()).collect();
    assert_eq!(codes, ["ZR I.1.1", "ZR II.1"]);
    assert_eq!(heads, ["ZR I", "ZR I.1", "ZR II"]);
    target.extended = false;
    let (list, sections) = api::podstawa::class_podstawa(&mut tx, &target)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let codes: Vec<&str> = list.iter().map(|r| r.code.as_str()).collect();
    let heads: Vec<&str> = sections.iter().map(|s| s.code.as_str()).collect();
    assert_eq!(codes, ["I.1.1"]);
    assert_eq!(heads, ["I", "I.1"]);
}

/// Stage 2c (2026-12-11): a loaded version whose text comes again typeset better (the exponents
/// and indices kept: CaCO3 -> CaCO₃, Ka -> K_a) is corrected in place, and no class is told the
/// official text changed; different words under the same version are still refused.
#[tokio::test]
async fn test_the_same_text_typeset_better_is_corrected_in_place() {
    let e = env(d(2026, 10, 1)).await;
    let (t, _) = e.polish_class("chem1").await;
    let file = |text: &str| {
        json!({ "subject": "chemia", "school_type": "lo", "version": "2024-09",
            "title": "Podstawa (test) - chemia", "source_url": "https://example.org/chemia",
            "published": "2024-07-01", "requirements": [{ "code": "I.1", "text": text }] })
        .to_string()
    };
    let plain = file("pisze wzór CaCO3 i stosuje Ka;");
    let better = file("pisze wzór CaCO₃ i stosuje K_a;");
    assert_eq!(api::podstawa::import(&e.owner, &plain).await.unwrap(), 0);
    assert_eq!(api::podstawa::import(&e.owner, &better).await.unwrap(), 0);
    let doc = e.get_json(&t, "/api/curriculum/chemia/lo").await;
    assert_eq!(
        doc["requirements"][0]["text"],
        json!("pisze wzór CaCO₃ i stosuje K_a;")
    );
    let updates = e.get_json(&t, "/api/curriculum/updates").await;
    assert_eq!(updates, json!([]));
    let other = file("pisze wzór CaSO4 i stosuje Ka;");
    assert!(api::podstawa::import(&e.owner, &other).await.is_err());

    // Stage 4c: a word or symbol the first reading missed, the file naming the code it
    // corrects (chemia SP 3.4's nuclide symbol was an image) - in place, no notice.
    let mut named: serde_json::Value =
        serde_json::from_str(&file("pisze wzór CaCO₃, ^A_Z E i stosuje K_a;")).unwrap();
    named["corrected"] = json!(["I.1"]);
    assert_eq!(
        api::podstawa::import(&e.owner, &named.to_string())
            .await
            .unwrap(),
        0
    );
    let doc = e.get_json(&t, "/api/curriculum/chemia/lo").await;
    assert_eq!(
        doc["requirements"][0]["text"],
        json!("pisze wzór CaCO₃, ^A_Z E i stosuje K_a;")
    );
    assert_eq!(e.get_json(&t, "/api/curriculum/updates").await, json!([]));
    named["corrected"] = json!(["I.9"]);
    assert!(
        api::podstawa::import(&e.owner, &named.to_string())
            .await
            .is_err()
    );
}

/// Stage 3a (2026-12-11): a requirement the first reading of the same version missed (muzyka I.1)
/// is added in place, without an update notice; one removed still needs a new version label.
#[tokio::test]
async fn test_a_requirement_the_first_reading_missed_is_added_in_place() {
    let e = env(d(2026, 10, 1)).await;
    let (t, _) = e.polish_class("muz1").await;
    let file = |reqs: serde_json::Value| {
        json!({ "subject": "muzyka", "school_type": "lo", "version": "2024-09",
            "title": "Podstawa (test) - muzyka", "source_url": "https://example.org/muzyka",
            "published": "2024-07-01", "requirements": reqs })
        .to_string()
    };
    let first = file(json!([{ "code": "I.2.1", "text": "podejmuje aktywność muzyczną;" }]));
    let full = file(json!([
        { "code": "I.1", "text": "wykorzystuje w praktyce wykonawczej wiedzę." },
        { "code": "I.2.1", "text": "podejmuje aktywność muzyczną;" }
    ]));
    assert_eq!(api::podstawa::import(&e.owner, &first).await.unwrap(), 0);
    assert_eq!(api::podstawa::import(&e.owner, &full).await.unwrap(), 0);
    let doc = e.get_json(&t, "/api/curriculum/muzyka/lo").await;
    let codes: Vec<&str> = doc["requirements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["code"].as_str().unwrap())
        .collect();
    assert_eq!(codes, ["I.1", "I.2.1"]);
    assert_eq!(e.get_json(&t, "/api/curriculum/updates").await, json!([]));
    assert!(api::podstawa::import(&e.owner, &first).await.is_err());
}

/// Phase 25 B2 (2026-12-12): optional marks reach a document loaded before them - in place, with
/// no update told to any class (the official text did not change); the curriculum API serves
/// them; only the act's own words are taken.
#[tokio::test]
async fn test_optional_marks_reach_a_loaded_document_without_an_update() {
    let e = env(d(2026, 10, 1)).await;
    let (t, _) = e.polish_class("fiz1").await;
    let file = |fifteen: Value| {
        json!({ "subject": "fizyka", "school_type": "lo", "version": "2024-09",
            "title": "Podstawa (test) - fizyka", "source_url": "https://example.org/fizyka",
            "published": "2024-07-01", "requirements": [
                { "code": "I.1", "text": "posługuje się materiałami pomocniczymi;" },
                fifteen
            ] })
        .to_string()
    };
    let text = "opisuje ruch względny;";
    let plain = file(json!({ "code": "I.15", "text": text }));
    let marked = file(json!({ "code": "I.15", "text": text, "optional": "fakultatywne" }));
    assert_eq!(api::podstawa::import(&e.owner, &plain).await.unwrap(), 0);
    assert_eq!(api::podstawa::import(&e.owner, &marked).await.unwrap(), 0);
    let doc = e.get_json(&t, "/api/curriculum/fizyka/lo").await;
    let reqs = doc["requirements"].as_array().unwrap();
    assert_eq!(reqs[0]["code"], "I.1");
    assert_eq!(reqs[0]["optional"], Value::Null);
    assert_eq!(reqs[1]["optional"], "fakultatywne");
    assert_eq!(e.get_json(&t, "/api/curriculum/updates").await, json!([]));
    // Loading it again changes nothing; a word not the act's is refused.
    assert_eq!(api::podstawa::import(&e.owner, &marked).await.unwrap(), 0);
    let odd = file(json!({ "code": "I.15", "text": text, "optional": "opcjonalne" }));
    assert!(api::podstawa::import(&e.owner, &odd).await.is_err());
}

/// 2026-12-12 (found by Phase 25 B3's browser check): a tag picked from the podstawa comes with the
/// act's whole text - polski I.1.1 has 320 characters, more than a tag holds - and the lesson could
/// not be saved. The server now gives it its official text cut to fit, as a generated plan's tags
/// are; a code outside the class's part of the podstawa becomes a tag of the teacher's own.
#[tokio::test]
async fn test_a_tag_picked_with_a_long_official_text_is_saved_fitted() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("tag1").await;
    api::podstawa::import(&e.owner, &std::fs::read_to_string(FILE).unwrap())
        .await
        .unwrap();
    let file: Value = serde_json::from_str(&std::fs::read_to_string(FILE).unwrap()).unwrap();
    let official = |code: &str| {
        file["requirements"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["code"] == code)
            .unwrap()["text"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let long = official("I.1.1");
    assert!(long.chars().count() > 300);
    let pid = e.ready_programme(&t, &class_id, 0).await;
    let ls = e.plan(&t, &pid).await["lessons"]
        .as_array()
        .unwrap()
        .clone();
    let url = format!("/api/lessons/{}", ls[0]["id"].as_str().unwrap());
    let tags = json!([
        { "code": "I.1.1", "text": long, "stage": "introduce" },
        { "code": "ZR I.1.3", "text": official("ZR I.1.3"), "stage": "check" }
    ]);
    let body = json!({ "topic": ls[0]["topic"], "objectives": ls[0]["objectives"],
        "activities": ls[0]["activities"], "requirements": tags });
    let (st, l, _) = e.call("PUT", &url, Some(&t), Some(body)).await;
    assert_eq!(st, axum::http::StatusCode::OK, "{l}");
    let saved = l["requirements"][0]["text"].as_str().unwrap();
    assert_eq!(l["requirements"][0]["code"], "I.1.1");
    assert!(
        saved.chars().count() <= 300 && saved.ends_with('\u{2026}'),
        "{saved}"
    );
    assert!(long.starts_with(saved.trim_end_matches('\u{2026}')));
    // The class is in zakres podstawowy: the extended code is no code of its part.
    assert_eq!(l["requirements"][1]["code"], Value::Null);
    assert_eq!(l["requirements"][1]["text"], official("ZR I.1.3"));
}

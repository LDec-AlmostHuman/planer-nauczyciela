//! 2026-11-10 (the pilot teacher): the official podstawa of technik reklamy 333907 (PGF.07, PGF.08) from
//! Dz.U. 2019 poz. 991 ze zm., loaded with `portalctl import-podstawa`; re-running is a no-op.
//! Generation uses it: a PGF.08 class gets PGF.08 codes with their official texts.

mod common;

use common::plan::lessons;
use common::{d, env};
use serde_json::{Value, json};

const FILE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../data/podstawa/technik-reklamy-333907.json"
);

#[tokio::test]
async fn test_official_technik_reklamy_podstawa_loads_once() {
    let text = std::fs::read_to_string(FILE).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    let reqs = file["requirements"].as_array().unwrap();
    assert_eq!(reqs.len(), 99, "16 units of PGF.07 and PGF.08");
    for r in reqs {
        let code = r["code"].as_str().unwrap();
        let parts: Vec<&str> = code.split('.').collect();
        assert!(
            parts.len() == 4
                && parts[0] == "PGF"
                && ["07", "08"].contains(&parts[1])
                && parts[2..].iter().all(|p| p.parse::<u8>().is_ok()),
            "code {code}"
        );
        // Criteria are numbered "1) ..."; effects keep only their own "a) b)" sub-items.
        let text = r["text"].as_str().unwrap();
        let numbered = text
            .as_bytes()
            .windows(3)
            .any(|w| w[0].is_ascii_digit() && w[1] == b')' && w[2] == b' ');
        assert!(!numbered, "criteria leaked: {code}");
    }

    let e = env(d(2026, 10, 1)).await;
    let (t, _) = e.polish_class("tr1").await;
    assert_eq!(api::podstawa::import(&e.owner, &text).await.unwrap(), 0);
    // Seeding again (dev reseed, kit setup) loads nothing new.
    assert_eq!(api::podstawa::import(&e.owner, &text).await.unwrap(), 0);
    let doc = e
        .get_json(&t, "/api/curriculum/marketing_reklama/technikum")
        .await;
    assert_eq!(doc["version"], "2019-09");
    let plan = doc["requirements"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["code"] == "PGF.08.3.6")
        .unwrap()
        .clone();
    assert_eq!(plan["text"], "opracowuje plan kampanii reklamowej");

    // The same version label with another text is refused.
    let changed = text.replace(
        "opracowuje plan kampanii reklamowej",
        "opracowuje plan kampanii",
    );
    assert!(api::podstawa::import(&e.owner, &changed).await.is_err());
}

const OCR: &str = include_str!("../../../../data/import-fixtures/zkr-ocr.txt");

#[tokio::test]
async fn test_fill_of_a_pgf08_class_uses_only_its_official_codes() {
    let e = env(d(2026, 10, 1)).await;
    let (t, _) = e.polish_class("tr2").await;
    let text = std::fs::read_to_string(FILE).unwrap();
    api::podstawa::import(&e.owner, &text).await.unwrap();
    let official: Value = serde_json::from_str(&text).unwrap();
    let official = official["requirements"].as_array().unwrap().clone();
    let body = json!({
        "name": "2HR", "subject": "marketing_reklama", "school_type": "technikum",
        "study_form": "dzienna", "grade": 2, "qualification": "pgf08",
        "voivodeship": "mazowieckie", "school_year": "2026/2027", "cohort": "sep", "graduating": false,
        "calendar": { "start": "2026-09-02", "end": "2027-06-25", "breaks": [],
                      "pattern": { "type": "weekly", "per_weekday": [0, 0, 3, 0, 0, 0, 0] } }
    });
    let class = e.post_json(&t, "/api/classes", Some(body)).await;
    let class_id = class["id"].as_str().expect("class").to_string();
    let parsed = e
        .post_json(&t, "/api/rozklad/parse", Some(json!({ "text": OCR })))
        .await;
    let names: Vec<Value> = parsed["topics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["topic"].clone())
        .collect();
    let url = format!("/api/classes/{class_id}/programme/import");
    let p = e
        .post_json(
            &t,
            &url,
            Some(json!({ "topics": names, "source": "ZKR.pdf" })),
        )
        .await;
    let pid = p["id"].as_str().unwrap().to_string();
    e.post_json(&t, &format!("/api/programmes/{pid}/fill"), None)
        .await;
    e.drain().await;
    let all = lessons(&e.plan(&t, &pid).await);
    assert_eq!(all.len(), 90);
    let mut seen = std::collections::HashSet::new();
    for l in &all {
        for r in l["requirements"].as_array().unwrap() {
            let code = r["code"].as_str().expect("a podstawa code");
            assert!(
                code.starts_with("PGF.08."),
                "{code}: only the class's qualification"
            );
            let o = official
                .iter()
                .find(|o| o["code"] == code)
                .expect("official code");
            let text = r["text"].as_str().unwrap();
            assert!(
                o["text"]
                    .as_str()
                    .unwrap()
                    .starts_with(text.trim_end_matches('\u{2026}'))
            );
            seen.insert(code.to_string());
        }
    }
    assert!(seen.len() > 10, "{} codes", seen.len());
    // 2026-11-10: the course is a list of timed steps adding up to 45 minutes, and every unit's
    // test lesson checks the requirements its unit worked on.
    for l in &all {
        let steps: Vec<&str> = l["activities"].as_str().unwrap().lines().collect();
        assert!(steps.len() >= 3, "{l}");
        let minutes: u32 = steps
            .iter()
            .map(|s| s.split(" min - ").next().unwrap().parse::<u32>().unwrap())
            .sum();
        assert_eq!(minutes, 45, "{l}");
    }
    let tests: Vec<&Value> = all.iter().filter(|l| l["topic"] == "Zaliczenie").collect();
    assert!(!tests.is_empty());
    for l in tests {
        let reqs = l["requirements"].as_array().unwrap();
        assert!(
            !reqs.is_empty() && reqs.iter().all(|r| r["stage"] == "check"),
            "{l}"
        );
    }
    let map = e
        .get_json(&t, &format!("/api/programmes/{pid}/requirements"))
        .await;
    let items = map["items"].as_array().unwrap();
    assert!(items.iter().all(|i| i["official"] == true), "{map}");
}

//! Phase 25 B4 (2026-12-12): "Działy w tym roku" on the real historia text (59 działy, Dz.U. 2024
//! poz. 1019) - chosen by the class's teacher, used by the assistant's podstawa, kept with the
//! document it was made for, and left behind when the class moves to the next school year.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use serde_json::{Value, json};

fn file(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/../../../data/podstawa/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

fn codes(v: &Value) -> Vec<&str> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect()
}

/// The class's podstawa as the year plan and the studio get it.
async fn assistant_codes(e: &common::Env, class_id: &str) -> Vec<String> {
    let mut tx = db::system_tx(&e.owner).await.unwrap();
    let class = db::classes::get(&mut tx, class_id.parse().unwrap())
        .await
        .unwrap()
        .unwrap();
    let (list, _) = api::podstawa::class_podstawa(&mut tx, &(&class).into())
        .await
        .unwrap();
    list.into_iter().map(|r| r.code).collect()
}

#[tokio::test]
async fn test_a_class_chooses_its_dzialy_for_the_year() {
    let e = env(d(2026, 10, 1)).await;
    for f in [
        "historia-lo-technikum-2024.json",
        "geografia-lo-technikum-2024.json",
    ] {
        api::podstawa::import(&e.owner, &file(f)).await.unwrap();
    }
    let (t, class_id) = e.polish_class("dz1").await;
    let class = format!("/api/classes/{class_id}");
    let subject = |s: &str| {
        let s = s.to_string();
        let (e, t, class) = (&e, &t, &class);
        async move {
            let mut body = e.get_json(t, class).await;
            body["subject"] = json!(s);
            let (st, v, _) = e.call("PUT", class, Some(t), Some(body)).await;
            assert_eq!(st, StatusCode::OK, "{v}");
        }
    };
    subject("historia").await;
    let url = format!("{class}/dzialy");
    let v = e.get_json(&t, &url).await;
    assert_eq!(v["dzialy"].as_array().unwrap().len(), 59);
    assert_eq!(v["dzialy"][0]["code"], "I");
    assert_eq!(v["chosen"], json!([]));
    let all = assistant_codes(&e, &class_id).await;

    // A dział the podstawa does not have, or one named twice, is refused.
    for bad in [json!(["I", "LX"]), json!(["I", "I"])] {
        let (st, v, _) = e
            .call("PUT", &url, Some(&t), Some(json!({ "codes": bad })))
            .await;
        assert_eq!(
            (st, &v["error"]),
            (StatusCode::BAD_REQUEST, &json!("invalid_dzialy"))
        );
    }
    // Chosen in any order, kept in the document's.
    let v = e
        .put_json(&t, &url, json!({ "codes": ["III", "I", "II"] }))
        .await;
    assert_eq!(codes(&v["chosen"]), ["I", "II", "III"]);
    let year = assistant_codes(&e, &class_id).await;
    assert!(
        !year.is_empty() && year.len() < all.len() / 5,
        "{}",
        year.len()
    );
    assert!(year.iter().all(|c| {
        let d = c.trim_start_matches("ZR ").split('.').next().unwrap();
        ["I", "II", "III"].contains(&d)
    }));

    // Another subject's I-III are not these: geografia is not narrowed; back on historia the
    // choice holds again.
    subject("geografia").await;
    assert_eq!(e.get_json(&t, &url).await["chosen"], json!([]));
    let geo = assistant_codes(&e, &class_id).await;
    assert!(
        geo.iter()
            .any(|c| !["I", "II", "III"].contains(&c.split('.').next().unwrap())),
        "every dział"
    );
    subject("historia").await;
    assert_eq!(
        codes(&e.get_json(&t, &url).await["chosen"]),
        ["I", "II", "III"]
    );

    // A lesson's own tag may come from any dział.
    let pid = e.ready_programme(&t, &class_id, 0).await;
    let ls = e.plan(&t, &pid).await["lessons"]
        .as_array()
        .unwrap()
        .clone();
    let tags = json!([{ "code": "XL.1", "text": "x", "stage": "introduce" }]);
    let body = json!({ "topic": ls[0]["topic"], "objectives": ls[0]["objectives"],
        "activities": ls[0]["activities"], "requirements": tags });
    let l = e
        .put_json(
            &t,
            &format!("/api/lessons/{}", ls[0]["id"].as_str().unwrap()),
            body,
        )
        .await;
    assert_eq!(l["requirements"][0]["code"], "XL.1", "{l}");

    // Everything chosen is no choice; the next school year starts with none.
    let every: Vec<String> = (e.get_json(&t, &url).await["dzialy"].as_array().unwrap())
        .iter()
        .map(|d| d["code"].as_str().unwrap().to_string())
        .collect();
    let v = e.put_json(&t, &url, json!({ "codes": every })).await;
    assert_eq!(v["chosen"], json!([]));
    e.put_json(&t, &url, json!({ "codes": ["IV"] })).await;
    let new = e.post_json(&t, &format!("{class}/next-year"), None).await;
    let nid = new["id"].as_str().unwrap_or_else(|| panic!("{new}"));
    let next = e.get_json(&t, &format!("/api/classes/{nid}/dzialy")).await;
    assert_eq!(next["chosen"], json!([]));
    assert_eq!(codes(&e.get_json(&t, &url).await["chosen"]), ["IV"]);
}

//! Phase 23 Stage 2: a class ready for homework - a final pack, three register numbers with PINs and
//! the class's code - a homework given now, and a pupil signed in (steps H4 and H5 tests).

use super::Env;
use axum::http::StatusCode;
use chrono::{Duration, Utc};
use serde_json::{Value, json};

pub const EXAM: &str = "Sprawdzian\nZadanie 1. Kto napisał „Dziady”? Wybierz. (1 pkt)\nA. Adam Mickiewicz\nB. Juliusz Słowacki\nZadanie 2. W którym roku ukazały się „Ballady i romanse”? (2 pkt)\nZadanie 3. Opisz bohatera romantycznego. (3 pkt)\nKlucz\n1. A\n2. 1822\n3. Buntownik, samotnik.\n";

pub struct Class {
    /// The class's id.
    pub id: String,
    pub teacher: String,
    pub hw: String,
    pub pupil: String,
    pub pins: Vec<String>,
    pub design: String,
}

/// A class with a ready pack, three numbers with PINs and a code.
pub async fn class(e: &Env, prefix: &str) -> Class {
    let (teacher, class_id) = e.polish_class(prefix).await;
    let url = e.final_design(&teacher, &class_id).await;
    let code = e
        .post_json(
            &teacher,
            &format!("/api/classes/{class_id}/pupils/code"),
            None,
        )
        .await["code"]["code"]
        .as_str()
        .unwrap()
        .to_string();
    let seats = e
        .post_json(
            &teacher,
            &format!("/api/classes/{class_id}/seats"),
            Some(json!({ "count": 3 })),
        )
        .await;
    let pins = seats["slips"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["pin"].as_str().unwrap().to_string())
        .collect();
    Class {
        id: class_id.clone(),
        teacher,
        hw: format!("/api/classes/{class_id}/homework"),
        pupil: format!("/api/public/class/{code}"),
        pins,
        design: url.rsplit('/').next().unwrap().to_string(),
    }
}

/// A homework given now for two days, with a time limit.
pub async fn given(e: &Env, c: &Class, body: Value, minutes: Option<i64>) -> (String, Value) {
    let v = e.post_json(&c.teacher, &c.hw, Some(body)).await;
    let one = format!("{}/{}", c.hw, v["id"].as_str().unwrap());
    let mut b = json!({ "title": v["title"], "intro": v["intro"], "variants": v["variants"], "key": v["key"], "scale": v["scale"],
        "opens_at": (Utc::now() - Duration::minutes(1)).to_rfc3339(), "closes_at": (Utc::now() + Duration::days(2)).to_rfc3339(),
        "minutes": minutes, "block_paste": true });
    let v = e.put_json(&c.teacher, &one, b.take()).await;
    assert!(v["id"].is_string(), "{v}");
    let v = e.post_json(&c.teacher, &format!("{one}/give"), None).await;
    assert!(v["given_at"].is_string(), "{v}");
    (one, v)
}

pub async fn sign_in(e: &Env, c: &Class, number: usize) -> String {
    let (st, v, cookie) = e
        .call(
            "POST",
            &format!("{}/pupil", c.pupil),
            None,
            Some(json!({ "number": number, "pin": c.pins[number - 1] })),
        )
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    cookie.unwrap()
}

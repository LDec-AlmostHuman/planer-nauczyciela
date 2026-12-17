//! Phase 23 Stage 2, step H2 (the user, 2026-12-11: "Register no. + PIN"): the class's register
//! numbers and PINs, the pupil's sign-in on the class's page, and what guards it - the class's
//! own teacher only, the flag, the limit of wrong PINs per number.

mod common;

use axum::http::StatusCode;
use common::{Env, d, env};
use serde_json::{Value, json};

/// A class with a code; returns (teacher, seats URL, the pupils' sign-in URL).
async fn class_with_code(e: &Env, prefix: &str) -> (String, String, String) {
    let (t, class_id) = e.polish_class(prefix).await;
    let code = e
        .post_json(&t, &format!("/api/classes/{class_id}/pupils/code"), None)
        .await["code"]["code"]
        .as_str()
        .unwrap()
        .to_string();
    (
        t,
        format!("/api/classes/{class_id}/seats"),
        format!("/api/public/class/{code}/pupil"),
    )
}

fn pin_of(v: &Value, number: i64) -> String {
    v["slips"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["number"] == number)
        .unwrap()["pin"]
        .as_str()
        .unwrap()
        .to_string()
}

async fn sign_in(
    e: &Env,
    url: &str,
    number: i64,
    pin: &str,
) -> (StatusCode, Value, Option<String>) {
    e.call(
        "POST",
        url,
        None,
        Some(json!({ "number": number, "pin": pin })),
    )
    .await
}

#[tokio::test]
async fn test_numbers_pins_and_the_pupils_session() {
    let e = env(d(2026, 10, 1)).await;
    let (t, seats, pupil) = class_with_code(&e, "ps1").await;
    let v = e.post_json(&t, &seats, Some(json!({ "count": 25 }))).await;
    assert_eq!(v["numbers"].as_array().unwrap().len(), 25);
    let slips = v["slips"].as_array().unwrap();
    assert_eq!(slips.len(), 25);
    assert!(slips.iter().all(|s| {
        let p = s["pin"].as_str().unwrap();
        p.len() == 4 && p.bytes().all(|b| b.is_ascii_digit())
    }));
    let pin3 = pin_of(&v, 3);
    // More pupils later: only the new numbers get PINs; the list never shows a PIN.
    let v = e.post_json(&t, &seats, Some(json!({ "count": 27 }))).await;
    let new: Vec<i64> = v["slips"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["number"].as_i64().unwrap())
        .collect();
    assert_eq!(new, [26, 27]);
    let list = e.get_json(&t, &seats).await;
    assert_eq!(list["numbers"].as_array().unwrap().len(), 27);
    assert!(!list.to_string().contains("pin\":\""), "{list}");
    for bad in [0, 61] {
        let (st, v, _) = e
            .call("POST", &seats, Some(&t), Some(json!({ "count": bad })))
            .await;
        assert_eq!(
            (st, &v["error"]),
            (StatusCode::BAD_REQUEST, &json!("invalid_seat_count"))
        );
    }

    // The pupil signs in with number and PIN (spaces around the PIN are fine).
    let class = pupil.trim_end_matches("/pupil");
    assert_eq!(e.call("GET", class, None, None).await.1["homework"], true);
    let (st, v, cookie) = sign_in(&e, &pupil, 3, &format!(" {pin3} ")).await;
    assert_eq!((st, &v["number"]), (StatusCode::OK, &json!(3)), "{v}");
    let cookie = cookie.unwrap();
    assert!(cookie.starts_with("js_pupil="), "{cookie}");
    assert_eq!(
        e.call("GET", &pupil, Some(&cookie), None).await.1["number"],
        3
    );
    let (st, v, _) = e.call("GET", &pupil, None, None).await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::UNAUTHORIZED, &json!("no_pupil"))
    );
    // The session belongs to this class only.
    let (_, _, other) = class_with_code(&e, "ps1b").await;
    assert_eq!(
        e.call("GET", &other, Some(&cookie), None).await.0,
        StatusCode::UNAUTHORIZED
    );
    // The teacher's session is not a pupil's.
    assert_eq!(
        e.call("GET", &pupil, Some(&t), None).await.0,
        StatusCode::UNAUTHORIZED
    );

    // "Nowy PIN": the old PIN and its session end.
    let v = e
        .post_json(
            &t,
            &format!("{seats}/pins"),
            Some(json!({ "numbers": [3] })),
        )
        .await;
    assert_eq!(v["slips"].as_array().unwrap().len(), 1);
    let new3 = pin_of(&v, 3);
    assert_eq!(
        e.call("GET", &pupil, Some(&cookie), None).await.0,
        StatusCode::UNAUTHORIZED
    );
    if new3 != pin3 {
        assert_eq!(
            sign_in(&e, &pupil, 3, &pin3).await.0,
            StatusCode::UNAUTHORIZED
        );
    }
    let (st, _, cookie) = sign_in(&e, &pupil, 3, &new3).await;
    assert_eq!(st, StatusCode::OK);
    let (st, v, _) = e
        .call(
            "POST",
            &format!("{seats}/pins"),
            Some(&t),
            Some(json!({ "numbers": [40] })),
        )
        .await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::BAD_REQUEST, &json!("unknown_seat"))
    );

    // A number goes; signing out ends the session.
    let (st, v, _) = e
        .call("DELETE", &format!("{seats}/27"), Some(&t), None)
        .await;
    assert_eq!(
        (st, v["numbers"].as_array().unwrap().len()),
        (StatusCode::OK, 26)
    );
    let cookie = cookie.unwrap();
    assert_eq!(
        e.call("DELETE", &pupil, Some(&cookie), None).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        e.call("GET", &pupil, Some(&cookie), None).await.0,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn test_wrong_pins_lock_the_number_and_unknown_numbers_look_the_same() {
    let e = env(d(2026, 10, 1)).await;
    let (t, seats, pupil) = class_with_code(&e, "ps2").await;
    let v = e.post_json(&t, &seats, Some(json!({ "count": 3 }))).await;
    let (pin1, pin2) = (pin_of(&v, 1), pin_of(&v, 2));
    let wrong = if pin1 == "0000" { "1111" } else { "0000" };
    for typed in [wrong, "12", "abcd", "", wrong] {
        let (st, v, _) = sign_in(&e, &pupil, 1, typed).await;
        assert_eq!(
            (st, &v["error"]),
            (StatusCode::UNAUTHORIZED, &json!("wrong_pin")),
            "{typed}"
        );
    }
    // Five wrong: number 1 is locked for a while - even with the right PIN.
    let (st, v, _) = sign_in(&e, &pupil, 1, &pin1).await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::TOO_MANY_REQUESTS, &json!("rate_limited"))
    );
    // Number 2 is not.
    assert_eq!(sign_in(&e, &pupil, 2, &pin2).await.0, StatusCode::OK);
    // A number the class does not have answers like a wrong PIN.
    for n in [40, 0, 99] {
        let (st, v, _) = sign_in(&e, &pupil, n, "1234").await;
        assert_eq!(
            (st, &v["error"]),
            (StatusCode::UNAUTHORIZED, &json!("wrong_pin")),
            "{n}"
        );
    }
}

#[tokio::test]
async fn test_only_the_classs_teacher_and_only_with_the_flag() {
    let e = env(d(2026, 10, 1)).await;
    let (t, seats, pupil) = class_with_code(&e, "ps3").await;
    let (other, _) = e.polish_class("ps3b").await;
    assert_eq!(
        e.call("GET", &seats, Some(&other), None).await.0,
        StatusCode::NOT_FOUND
    );
    let (st, _, _) = e
        .call("POST", &seats, Some(&other), Some(json!({ "count": 3 })))
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let v = e.post_json(&t, &seats, Some(json!({ "count": 2 }))).await;
    let pin = pin_of(&v, 1);
    let e = e.with_config(|c| c.homework = false);
    assert_eq!(
        e.call("GET", &seats, Some(&t), None).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(sign_in(&e, &pupil, 1, &pin).await.0, StatusCode::NOT_FOUND);
    let f = e.get_json(&t, "/api/meta/features").await;
    assert_eq!(f["homework"], false, "{f}");
    let class = pupil.trim_end_matches("/pupil");
    assert_eq!(e.call("GET", class, None, None).await.1["homework"], false);
}

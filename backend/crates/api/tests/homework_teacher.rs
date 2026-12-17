//! Phase 23 Stage 2, step H3 (the user, 2026-12-11: "From pack + Wczytaj egzamin"): homework of a
//! class from a ready pack (karta pracy, kartkówka) or from an exam's text or file, the teacher's
//! changes, "Zadaj" with its window, taking back, deleting - and who may do it.

mod common;

use axum::http::StatusCode;
use chrono::{Duration, Utc};
use common::{Env, d, env};
use serde_json::{Value, json};

/// A class with a ready pack; returns (teacher, homework URL, design id).
async fn class_with_pack(e: &Env, prefix: &str) -> (String, String, String) {
    let (t, class_id) = e.polish_class(prefix).await;
    let url = e.final_design(&t, &class_id).await;
    let design = url.rsplit('/').next().unwrap().to_string();
    (t, format!("/api/classes/{class_id}/homework"), design)
}

fn window(minutes: Option<i64>) -> Value {
    json!({
        "opens_at": (Utc::now() - Duration::minutes(1)).to_rfc3339(),
        "closes_at": (Utc::now() + Duration::days(2)).to_rfc3339(),
        "minutes": minutes,
    })
}

/// The view's editable fields with `extra` laid over them.
fn edit(v: &Value, extra: Value) -> Value {
    let mut body = json!({
        "title": v["title"], "intro": v["intro"], "variants": v["variants"], "key": v["key"],
        "scale": v["scale"], "opens_at": v["opens_at"], "closes_at": v["closes_at"],
        "minutes": v["minutes"], "block_paste": v["block_paste"],
    });
    for (k, x) in extra.as_object().unwrap() {
        body[k] = x.clone();
    }
    body
}

async fn err(
    e: &Env,
    t: &str,
    method: &str,
    url: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let (st, v, _) = e.call(method, url, Some(t), body).await;
    (st, v["error"].clone())
}

#[tokio::test]
async fn test_homework_from_a_pack_given_taken_back_and_deleted() {
    let e = env(d(2026, 10, 1)).await;
    let (t, hw, design) = class_with_pack(&e, "hw1").await;
    let packs = e.get_json(&t, &format!("{hw}/packs")).await;
    let pack = &packs.as_array().unwrap()[0];
    assert_eq!(pack["design_id"], design.as_str(), "{packs}");
    let kinds: Vec<&str> = pack["kinds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| k.as_str().unwrap())
        .collect();
    assert!(
        kinds.contains(&"worksheet") && kinds.contains(&"quiz"),
        "{kinds:?}"
    );

    // A kartkówka: groups, key with the right options, a draft.
    let v = e
        .post_json(
            &t,
            &hw,
            Some(json!({ "from": "pack", "design_id": design, "kind": "quiz" })),
        )
        .await;
    assert_eq!(
        (
            v["source"].as_str(),
            v["given_at"].is_null(),
            v["locked"].as_bool()
        ),
        (Some("quiz"), true, Some(false)),
        "{v}"
    );
    let groups = v["variants"].as_array().unwrap();
    assert!(
        !groups.is_empty() && !groups[0]["tasks"].as_array().unwrap().is_empty(),
        "{v}"
    );
    assert_eq!(v["key"].as_array().unwrap().len(), groups.len());
    let id = v["id"].as_str().unwrap().to_string();
    let one = format!("{hw}/{id}");

    // "Zadaj" needs a window.
    assert_eq!(
        err(&e, &t, "POST", &format!("{one}/give"), None).await,
        (StatusCode::BAD_REQUEST, json!("invalid_window"))
    );
    let v = e.put_json(&t, &one, edit(&v, window(Some(20)))).await;
    assert_eq!(v["minutes"], 20, "{v}");
    let v = e.post_json(&t, &format!("{one}/give"), None).await;
    assert!(v["given_at"].is_string(), "{v}");
    let list = e.get_json(&t, &hw).await;
    assert_eq!(
        (
            list["items"].as_array().unwrap().len(),
            list["seats"].as_u64()
        ),
        (1, Some(0))
    );
    assert_eq!(list["items"][0]["started"], 0);
    assert!(list["items"][0].get("key").is_none() && list["items"][0].get("variants").is_none());

    // A given homework keeps a valid window; the teacher can still edit before anyone starts.
    let past = json!({ "closes_at": (Utc::now() - Duration::hours(1)).to_rfc3339() });
    assert_eq!(
        err(&e, &t, "PUT", &one, Some(edit(&v, past))).await,
        (StatusCode::BAD_REQUEST, json!("invalid_window"))
    );
    assert_eq!(
        err(&e, &t, "PUT", &one, Some(edit(&v, json!({ "minutes": 0 })))).await,
        (StatusCode::BAD_REQUEST, json!("invalid_minutes"))
    );
    let mut emptied = v["variants"].clone();
    emptied[0]["tasks"] = json!([]);
    assert_eq!(
        err(
            &e,
            &t,
            "PUT",
            &one,
            Some(edit(&v, json!({ "variants": emptied })))
        )
        .await,
        (StatusCode::BAD_REQUEST, json!("homework_empty"))
    );
    let v = e
        .put_json(
            &t,
            &one,
            edit(
                &v,
                json!({ "title": "Kartkówka - Inwokacja", "block_paste": false }),
            ),
        )
        .await;
    assert_eq!(
        (v["title"].as_str(), v["block_paste"].as_bool()),
        (Some("Kartkówka - Inwokacja"), Some(false))
    );
    let (st, v, _) = e
        .call("DELETE", &format!("{one}/give"), Some(&t), None)
        .await;
    assert_eq!((st, v["given_at"].is_null()), (StatusCode::OK, true));

    // A karta pracy: all of it, or part C when it has one.
    let v = e
        .post_json(
            &t,
            &hw,
            Some(json!({ "from": "pack", "design_id": design, "kind": "worksheet" })),
        )
        .await;
    assert_eq!(v["source"], "worksheet", "{v}");
    assert_eq!(v["variants"].as_array().unwrap().len(), 1);
    let (st, v, _) = e.call("POST", &hw, Some(&t), Some(json!({ "from": "pack", "design_id": design, "kind": "worksheet", "part_c_only": true }))).await;
    if pack["part_c"] == true {
        assert_eq!(st, StatusCode::OK, "{v}");
    } else {
        assert_eq!(
            (st, &v["error"]),
            (StatusCode::BAD_REQUEST, &json!("homework_empty"))
        );
    }
    // Not in the pack, or not a ready pack of this class.
    let body = json!({ "from": "pack", "design_id": design, "kind": "presentation" });
    assert_eq!(
        err(&e, &t, "POST", &hw, Some(body)).await,
        (StatusCode::BAD_REQUEST, json!("invalid_homework"))
    );
    let body = json!({ "from": "pack", "design_id": uuid::Uuid::new_v4(), "kind": "quiz" });
    assert_eq!(
        err(&e, &t, "POST", &hw, Some(body)).await,
        (StatusCode::BAD_REQUEST, json!("homework_pack_not_ready"))
    );

    let before = e.get_json(&t, &hw).await["items"].as_array().unwrap().len();
    let (st, _, _) = e.call("DELETE", &one, Some(&t), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        e.get_json(&t, &hw).await["items"].as_array().unwrap().len(),
        before - 1
    );
    assert_eq!(
        e.call("GET", &one, Some(&t), None).await.0,
        StatusCode::NOT_FOUND
    );
}

const EXAM: &str = "Sprawdzian - Romantyzm\nOdpowiadaj pełnymi zdaniami.\n\nZadanie 1. (1 pkt)\nKto napisał „Dziady”? Wybierz.\nA. Adam Mickiewicz\nB. Juliusz Słowacki\n\nZadanie 2. W którym roku ukazały się „Ballady i romanse”? (1 pkt)\n\nZadanie 3. Opisz bohatera romantycznego. (4 pkt)\n\nKlucz\n1. A\n2. 1822\n";

#[tokio::test]
async fn test_homework_from_an_exam_text_or_file() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("hw2").await;
    let hw = format!("/api/classes/{class_id}/homework");
    let v = e
        .post_json(&t, &hw, Some(json!({ "from": "exam", "text": EXAM })))
        .await;
    assert_eq!(
        (
            v["title"].as_str(),
            v["source"].as_str(),
            v["design_id"].is_null()
        ),
        (Some("Sprawdzian - Romantyzm"), Some("exam"), true),
        "{v}"
    );
    assert_eq!(v["intro"], "Odpowiadaj pełnymi zdaniami.");
    let tasks = v["variants"][0]["tasks"].as_array().unwrap();
    let kinds: Vec<&str> = tasks.iter().map(|t| t["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["choice", "calc", "open"]);
    assert_eq!(v["key"][0]["items"][0]["correct"], 0);
    // The teacher's own title wins; a text without tasks is not saved.
    let v = e
        .post_json(
            &t,
            &hw,
            Some(json!({ "from": "exam", "text": EXAM, "title": "Romantyzm - powtórka" })),
        )
        .await;
    assert_eq!(v["title"], "Romantyzm - powtórka");
    let body = json!({ "from": "exam", "text": "Tylko tekst bez zadań." });
    assert_eq!(
        err(&e, &t, "POST", &hw, Some(body)).await,
        (StatusCode::BAD_REQUEST, json!("homework_empty"))
    );
    let body = json!({ "from": "exam", "text": "x".repeat(100_001) });
    assert_eq!(
        err(&e, &t, "POST", &hw, Some(body)).await,
        (StatusCode::BAD_REQUEST, json!("exam_too_long"))
    );
    // A file: only its text comes back, for the teacher to check.
    let (st, v) = e
        .upload_to(
            &t,
            &format!("{hw}/exam-text"),
            "egzamin.txt",
            EXAM.as_bytes(),
            None,
        )
        .await;
    assert_eq!(
        (st, v["text"].as_str().map(|s| s.contains("Zadanie 3."))),
        (StatusCode::OK, Some(true)),
        "{v}"
    );
    let (st, v) = e
        .upload_to(&t, &format!("{hw}/exam-text"), "egzamin.exe", b"MZ", None)
        .await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::BAD_REQUEST, &json!("source_unsupported"))
    );
}

#[tokio::test]
async fn test_only_the_classs_teacher_and_only_with_the_flag() {
    let e = env(d(2026, 10, 1)).await;
    let (t, hw, design) = class_with_pack(&e, "hw3").await;
    let v = e
        .post_json(
            &t,
            &hw,
            Some(json!({ "from": "pack", "design_id": design, "kind": "quiz" })),
        )
        .await;
    let one = format!("{hw}/{}", v["id"].as_str().unwrap());
    let (other, other_class) = e.polish_class("hw3b").await;
    for (m, u) in [
        ("GET", hw.clone()),
        ("GET", one.clone()),
        ("DELETE", one.clone()),
        ("POST", format!("{one}/give")),
    ] {
        assert_eq!(
            e.call(m, &u, Some(&other), None).await.0,
            StatusCode::NOT_FOUND,
            "{m} {u}"
        );
    }
    // Another class's pack is not this class's.
    let body = json!({ "from": "pack", "design_id": design, "kind": "quiz" });
    let (st, v, _) = e
        .call(
            "POST",
            &format!("/api/classes/{other_class}/homework"),
            Some(&other),
            Some(body),
        )
        .await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::BAD_REQUEST, &json!("homework_pack_not_ready"))
    );
    let e = e.with_config(|c| c.homework = false);
    assert_eq!(
        e.call("GET", &hw, Some(&t), None).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        e.call("GET", &one, Some(&t), None).await.0,
        StatusCode::NOT_FOUND
    );
}

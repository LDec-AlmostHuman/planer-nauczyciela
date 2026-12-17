//! Phase 23 Stage 1 (the pilot teacher's prototype, the pupils' side): a final lesson pack shared with its
//! class ("Udostępnij uczniom"), what the pupils get with the class code - the pupils' materials
//! without the teacher's fields - "Zaktualizuj" and "Cofnij udostępnienie".

mod common;

use axum::http::StatusCode;
use common::{d, env};
use serde_json::{Value, json};

/// Paths of the keys pupils must never get: task and case answers, slide notes. The review's
/// check question keeps its answer (pupils check themselves in the browser).
fn teacher_keys(v: &Value, path: &str, out: &mut Vec<String>) {
    match v {
        Value::Object(o) => {
            for (k, x) in o {
                let p = format!("{path}.{k}");
                let check = path.ends_with(".check");
                if (k == "answer" && !check) || k == "notes" {
                    out.push(p.clone());
                }
                teacher_keys(x, &p, out);
            }
        }
        Value::Array(a) => {
            for (i, x) in a.iter().enumerate() {
                teacher_keys(x, &format!("{path}[{i}]"), out);
            }
        }
        _ => {}
    }
}

fn kinds(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|k| k.as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn test_a_final_pack_is_shared_without_the_teachers_fields() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("ps1").await;
    // Only a final pack ("Gotowa") can be shared.
    let draft = e.ready_design(&t, &class_id).await;
    let (st, v, _) = e
        .call("POST", &format!("{draft}/share"), Some(&t), None)
        .await;
    assert_eq!(
        (st, v["error"].clone()),
        (StatusCode::BAD_REQUEST, json!("share_not_ready"))
    );
    assert_eq!(
        e.get_json(&t, &format!("{draft}/share")).await["ready"],
        false
    );

    let url = e.final_design(&t, &class_id).await;
    let design_id = url.rsplit('/').next().unwrap().to_string();
    let v = e.get_json(&t, &format!("{url}/share")).await;
    assert_eq!(
        (v["ready"].clone(), v["shared_at"].clone()),
        (json!(true), Value::Null),
        "{v}"
    );
    let v = e.post_json(&t, &format!("{url}/share"), None).await;
    assert!(v["shared_at"].is_string(), "{v}");
    assert_eq!(
        (v["opens"].clone(), v["changed"].clone()),
        (json!(0), json!(false)),
        "{v}"
    );

    // The class's card: the lesson, no code yet; then the code.
    let card = format!("/api/classes/{class_id}/pupils");
    let v = e.get_json(&t, &card).await;
    assert!(v["code"].is_null(), "{v}");
    assert_eq!(v["lessons"][0]["design_id"], design_id.as_str(), "{v}");
    let v = e.post_json(&t, &format!("{card}/code"), None).await;
    let code = v["code"]["code"].as_str().unwrap().to_string();
    assert_eq!((code.len(), &code[4..5]), (9, "-"), "{v}");
    assert_eq!(v["code"]["open"], true, "{v}");

    // The pupils: no login, the code in any case, with or without the dash.
    let typed = code.replace('-', "").to_lowercase();
    let (st, page, _) = e
        .call("GET", &format!("/api/public/class/{typed}"), None, None)
        .await;
    assert_eq!(st, StatusCode::OK, "{page}");
    assert_eq!(page["name"], "4A");
    assert!(
        page.get("teacher").is_none() && page.get("school").is_none(),
        "{page}"
    );
    let lessons = page["lessons"].as_array().unwrap();
    assert_eq!(lessons.len(), 1);
    let got = kinds(&lessons[0]["kinds"]);
    assert!(!got.is_empty());
    for k in &got {
        assert!(domain::studio::kinds::for_pupils(k), "{k}");
    }
    for k in ["scenario", "answer_key", "quiz", "test"] {
        assert!(!got.iter().any(|g| g == k), "{k}");
    }

    let lesson = format!("/api/public/class/{code}/lessons/{design_id}");
    let (st, v, _) = e.call("GET", &lesson, None, None).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let mut found = Vec::new();
    teacher_keys(&v["materials"], "", &mut found);
    assert!(found.is_empty(), "teacher fields: {found:?}");
    // The worksheet is there, its tasks without answers (the mock's have them).
    let sheet = v["materials"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["kind"] == "worksheet");
    assert!(sheet.is_some_and(|m| !m["content"]["tasks"].as_array().unwrap().is_empty()));
    // A lesson of another class or a made-up one: not found.
    let other = format!("/api/public/class/{code}/lessons/{}", uuid::Uuid::new_v4());
    assert_eq!(
        e.call("GET", &other, None, None).await.0,
        StatusCode::NOT_FOUND
    );

    // The teacher's "Zobacz u ucznia" is a preview, not a visit.
    let (st, _, _) = e
        .call("GET", &format!("{lesson}?preview=true"), None, None)
        .await;
    assert_eq!(st, StatusCode::OK);
    // Opened once: a count only, on the teacher's card; the studio links to the pupils' page.
    let v = e.get_json(&t, &card).await;
    assert_eq!(v["lessons"][0]["opens"], 1, "{v}");
    assert_eq!(v["lessons"][0]["changed"], false, "{v}");
    let v = e.get_json(&t, &format!("{url}/share")).await;
    assert_eq!(
        (v["opens"].clone(), v["code"].clone()),
        (json!(1), json!(code)),
        "{v}"
    );
}

#[tokio::test]
async fn test_update_and_withdraw_a_shared_lesson() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("ps2").await;
    let url = e.final_design(&t, &class_id).await;
    let design_id = url.rsplit('/').next().unwrap().to_string();
    e.post_json(&t, &format!("{url}/share"), None).await;
    let card = format!("/api/classes/{class_id}/pupils");
    let code = e.post_json(&t, &format!("{card}/code"), None).await["code"]["code"]
        .as_str()
        .unwrap()
        .to_string();
    let lesson = format!("/api/public/class/{code}/lessons/{design_id}");
    e.call("GET", &lesson, None, None).await;

    // What pupils see stays as shared: an older snapshot shows "Zaktualizuj".
    sqlx::query("UPDATE shared_lessons SET materials = '[]'::jsonb")
        .execute(&e.owner)
        .await
        .unwrap();
    let v = e.get_json(&t, &format!("{url}/share")).await;
    assert_eq!(v["changed"], true, "{v}");
    assert_eq!(e.get_json(&t, &card).await["lessons"][0]["changed"], true);
    let v = e.post_json(&t, &format!("{url}/share"), None).await;
    assert_eq!(
        (v["changed"].clone(), v["opens"].clone()),
        (json!(false), json!(1)),
        "{v}"
    );
    let (_, v, _) = e.call("GET", &lesson, None, None).await;
    assert!(!v["materials"].as_array().unwrap().is_empty(), "{v}");

    // Another teacher of the school cannot share or withdraw it.
    let school: uuid::Uuid = e.get_json(&t, "/api/auth/me").await["user"]["school_id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    let pw = e.user(school, "inny@ps2.pl", domain::Role::Teacher).await;
    let other = e.login("inny@ps2.pl", &pw).await;
    for m in ["POST", "DELETE"] {
        let (st, _, _) = e.call(m, &format!("{url}/share"), Some(&other), None).await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{m}");
    }
    // Another teacher's class is not even found (as everywhere for teachers).
    for (m, uri) in [("POST", format!("{card}/code")), ("GET", card.clone())] {
        assert_eq!(
            e.call(m, &uri, Some(&other), None).await.0,
            StatusCode::NOT_FOUND,
            "{uri}"
        );
    }

    // "Cofnij udostępnienie": gone from the pupils' page at once.
    let v = e
        .call("DELETE", &format!("{url}/share"), Some(&t), None)
        .await
        .1;
    assert!(v["shared_at"].is_null(), "{v}");
    assert_eq!(
        e.call("GET", &lesson, None, None).await.0,
        StatusCode::NOT_FOUND
    );
    let (_, page, _) = e
        .call("GET", &format!("/api/public/class/{code}"), None, None)
        .await;
    assert_eq!(page["lessons"], json!([]));
    assert_eq!(e.get_json(&t, &card).await["lessons"], json!([]));
    // The teacher's actions are in the audit log; the pupils' visits are not.
    let actions: Vec<String> =
        sqlx::query_scalar("SELECT action FROM audit_log WHERE action LIKE '%share%' OR action LIKE 'class_code%' OR action LIKE 'lesson_%' ORDER BY id")
            .fetch_all(&e.owner)
            .await
            .unwrap();
    assert_eq!(
        actions,
        [
            "lesson_shared",
            "class_code_made",
            "lesson_share_updated",
            "lesson_unshared"
        ]
    );
}

//! Phase 21 (the user: approve / modify / regenerate "until 'generate the final documents'";
//! errors must show during the session): materials are drafts until approved, each shows its
//! checks and document errors at once, "Popraw" makes the next version from a note, and
//! "Generuj dokumenty końcowe" builds the whole pack into one ZIP.

mod common;

use axum::http::StatusCode;
use common::{d, env};
use serde_json::{Value, json};

fn kinds(v: &Value) -> Vec<String> {
    v["proposal"]["pack_scope"]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| k.as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn test_approve_every_material_then_the_package() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("dr1").await;
    let url = e.ready_design(&t, &class_id).await;
    let v = e.get_json(&t, &url).await;
    // Drafts, documents built without errors, the pack's checks in the view.
    assert!(v["checks"].is_array(), "{v}");
    for m in v["materials"].as_array().unwrap() {
        assert_eq!(m["approved"], false, "{m}");
        assert!(m["doc_error"].is_null(), "{m}");
    }
    assert!(v["final_at"].is_null());
    // Nothing final before every material is approved.
    let (st, body, _) = e
        .call("POST", &format!("{url}/final"), Some(&t), None)
        .await;
    assert_eq!(
        (st, body["error"].clone()),
        (StatusCode::BAD_REQUEST, json!("final_not_ready"))
    );
    let (st, _, _) = e
        .call("GET", &format!("{url}/package.zip"), Some(&t), None)
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    // The answer key is built from the others (Phase 21): nothing of its own to approve.
    let (st, _, _) = e
        .call(
            "PUT",
            &format!("{url}/materials/answer_key/approved"),
            Some(&t),
            Some(json!({ "approved": true })),
        )
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    for k in kinds(&v).into_iter().filter(|k| k != "answer_key") {
        let v = e
            .put_json(
                &t,
                &format!("{url}/materials/{k}/approved"),
                json!({ "approved": true }),
            )
            .await;
        let m = v["materials"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["kind"] == k.as_str())
            .unwrap()
            .clone();
        assert_eq!(m["approved"], true, "{k}: {v}");
    }
    let (st, v, _) = e
        .call("POST", &format!("{url}/final"), Some(&t), None)
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert!(v["final_at"].is_string(), "{v}");
    let (st, ct, bytes) = e.bytes(&t, &format!("{url}/package.zip")).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(ct, "application/zip");
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let names: Vec<String> = (0..z.len())
        .map(|i| z.by_index(i).unwrap().name().to_string())
        .collect();
    for f in [
        "scenariusz.docx",
        "prezentacja.pptx",
        "karta-pracy.docx",
        "karta-pracy-klucz.docx",
        "kartkowka-klucz.docx",
        // Phase 21: the pilot teacher's default pack adds the pupils' note and the answer key.
        "notatka.docx",
        "klucz-odpowiedzi.docx",
    ] {
        assert!(names.iter().any(|n| n == f), "{f} in {names:?}");
    }
    // A later change makes that material a draft again; the package waits for it.
    let m = format!("{url}/materials/worksheet");
    let mut content = e.material(&t, &url, "worksheet").await["content"].clone();
    content["title"] = json!("Karta pracy - poprawiona");
    let (st, _, _) = e
        .call("PUT", &m, Some(&t), Some(json!({ "content": content })))
        .await;
    assert_eq!(st, StatusCode::OK);
    let v = e.get_json(&t, &url).await;
    let ws = v["materials"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["kind"] == "worksheet")
        .unwrap()
        .clone();
    assert_eq!(ws["approved"], false, "{ws}");
    let (st, body, _) = e
        .call("GET", &format!("{url}/package.zip"), Some(&t), None)
        .await;
    assert_eq!(
        (st, body["error"].clone()),
        (StatusCode::BAD_REQUEST, json!("final_not_ready"))
    );
}

#[tokio::test]
async fn test_a_document_error_blocks_approval() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("dr2").await;
    let url = e.ready_design(&t, &class_id).await;
    e.get_json(&t, &url).await;
    // As if the quiz's documents had failed to build after its last change.
    sqlx::query("UPDATE lesson_materials SET doc_error = '{\"file\": \"kartkowka.docx\", \"detail\": \"x\"}' WHERE kind = 'quiz'")
        .execute(&e.owner)
        .await
        .unwrap();
    let v = e.get_json(&t, &url).await;
    let quiz = v["materials"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["kind"] == "quiz")
        .unwrap()
        .clone();
    assert_eq!(quiz["doc_error"]["file"], "kartkowka.docx", "{quiz}");
    let (st, body, _) = e
        .call(
            "PUT",
            &format!("{url}/materials/quiz/approved"),
            Some(&t),
            Some(json!({ "approved": true })),
        )
        .await;
    assert_eq!(
        (st, body["error"].clone()),
        (StatusCode::BAD_REQUEST, json!("material_doc_error"))
    );
    // The next change of the quiz builds its documents again; the error goes.
    let m = format!("{url}/materials/quiz");
    let content = e.material(&t, &url, "quiz").await["content"].clone();
    let (st, _, _) = e
        .call("PUT", &m, Some(&t), Some(json!({ "content": content })))
        .await;
    assert_eq!(st, StatusCode::OK);
    let v = e.get_json(&t, &url).await;
    let quiz = v["materials"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["kind"] == "quiz")
        .unwrap()
        .clone();
    assert!(quiz["doc_error"].is_null(), "{quiz}");
}

#[tokio::test]
async fn test_popraw_makes_the_next_version_from_a_note() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("dr3").await;
    let url = e.ready_design(&t, &class_id).await;
    e.put_json(
        &t,
        &format!("{url}/materials/scenario/approved"),
        json!({ "approved": true }),
    )
    .await;
    let (st, body, _) = e
        .call(
            "POST",
            &format!("{url}/materials/scenario/regenerate"),
            Some(&t),
            Some(json!({ "note": "x".repeat(1001) })),
        )
        .await;
    assert_eq!(
        (st, body["error"].clone()),
        (StatusCode::BAD_REQUEST, json!("invalid_note"))
    );
    let (st, v, _) = e
        .call(
            "POST",
            &format!("{url}/materials/scenario/regenerate"),
            Some(&t),
            Some(json!({ "note": "Więcej pracy w parach." })),
        )
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let job = v["jobs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|j| j["kind"] == "scenario")
        .unwrap()
        .clone();
    assert_eq!(job["status"], "queued", "{job}");
    e.drain().await;
    let v = e.get_json(&t, &url).await;
    let sc = v["materials"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["kind"] == "scenario")
        .unwrap()
        .clone();
    assert_eq!(sc["approved"], false, "{sc}");
    assert!(sc["versions"].as_i64().unwrap() >= 1, "{sc}");
    // Without a body it is made again, as before.
    let (st, _, _) = e
        .call(
            "POST",
            &format!("{url}/materials/scenario/regenerate"),
            Some(&t),
            None,
        )
        .await;
    assert_eq!(st, StatusCode::OK);
}

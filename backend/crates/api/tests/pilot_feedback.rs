//! Phase 16 (the pilot teacher's demo feedback): class profile kind and scope, culture references on lessons,
//! the single-lesson suggestion for a new topic, the class files (rozkład scan/photo) and the
//! plan-tracking switch.

mod common;

use axum::http::StatusCode;
use common::plan::{id, lessons};
use common::{d, env};
use domain::Role;
use serde_json::json;

#[tokio::test]
async fn test_profile_kind_is_validated_and_saved() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("p16a").await;
    let url = format!("/api/classes/{class_id}/profile");
    let ok =
        json!({ "profile_kind": "medyczny", "extended": true, "homework": false, "equipment": [] });
    let (st, v, _) = e.call("PUT", &url, Some(&t), Some(ok)).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    // Phase 24 B ("inna (wpisz)"): the teacher's own profile is kept as written, but one line
    // of at most 80 characters.
    for bad in [json!("x".repeat(81)), json!("dwie\nlinie"), json!("   ")] {
        let (st, _, _) = e
            .call("PUT", &url, Some(&t), Some(json!({ "profile_kind": bad })))
            .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{bad}");
    }
    let class = e.get_json(&t, &format!("/api/classes/{class_id}")).await;
    assert_eq!(class["studio_profile"]["profile_kind"], "medyczny");
    assert_eq!(class["studio_profile"]["extended"], true);
    let own = json!({ "profile_kind": "mundurowy", "extended": false, "homework": false, "equipment": [] });
    let (st, v, _) = e.call("PUT", &url, Some(&t), Some(own)).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let class = e.get_json(&t, &format!("/api/classes/{class_id}")).await;
    assert_eq!(class["studio_profile"]["profile_kind"], "mundurowy");
}

#[tokio::test]
async fn test_culture_refs_on_lessons_and_topic_suggestion() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("p16b").await;
    let pid = e.ready_programme(&t, &class_id, 0).await;
    let ls = lessons(&e.plan(&t, &pid).await);
    // Generated lessons carry culture references; homework is off by default.
    assert!(
        ls[0]["culture_refs"]
            .as_array()
            .is_some_and(|a| !a.is_empty()),
        "{}",
        ls[0]
    );
    assert!(ls.iter().all(|l| l["homework"].is_null()));
    let lid = id(&ls[1]);
    let s = e
        .post_json(
            &t,
            &format!("/api/lessons/{lid}/suggest"),
            Some(json!({ "topic": "Bohater romantyczny w popkulturze" })),
        )
        .await;
    assert_eq!(s["topic"], "Bohater romantyczny w popkulturze", "{s}");
    assert!(s["objectives"].as_array().is_some_and(|a| !a.is_empty()));
    // The suggestion does not save anything.
    let again = lessons(&e.plan(&t, &pid).await);
    assert_eq!(again[1]["topic"], ls[1]["topic"]);
    // The teacher saves the culture references with the lesson.
    let body = json!({ "topic": "Nowy temat", "objectives": ["Uczeń wie"], "activities": "Przebieg",
        "culture_refs": [" Batman i Frodo ", ""] });
    let saved = e.put_json(&t, &format!("/api/lessons/{lid}"), body).await;
    assert_eq!(saved["culture_refs"], json!(["Batman i Frodo"]), "{saved}");
    let too_many = json!({ "topic": "T", "culture_refs": vec!["x"; 7] });
    let (st, _, _) = e
        .call(
            "PUT",
            &format!("/api/lessons/{lid}"),
            Some(&t),
            Some(too_many),
        )
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_class_files_upload_download_and_owner_rules() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("p16c").await;
    let url = format!("/api/classes/{class_id}/files");
    let (st, list) = e
        .upload_to(&t, &url, "Rozkład 4A.pdf", b"%PDF-1.4 demo", None)
        .await;
    assert_eq!(st, StatusCode::OK, "{list}");
    assert_eq!(list[0]["file_name"], "Rozkład 4A.pdf");
    let fid = list[0]["id"].as_str().unwrap().to_string();
    let (st, ct, bytes) = e.bytes(&t, &format!("{url}/{fid}")).await;
    assert_eq!(
        (st, ct.as_str(), bytes.as_slice()),
        (
            StatusCode::OK,
            "application/pdf",
            b"%PDF-1.4 demo".as_slice()
        )
    );
    let (st, _) = e.upload_to(&t, &url, "program.exe", b"MZ", None).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    // Another teacher of the school cannot upload or delete.
    let school = db_school(&e, &t).await;
    let other = e
        .login(
            "ola@p16c.pl",
            &e.user(school, "ola@p16c.pl", Role::Teacher).await,
        )
        .await;
    let (st, _) = e.upload_to(&other, &url, "x.pdf", b"%PDF", None).await;
    assert_ne!(st, StatusCode::OK);
    let (st, _, _) = e
        .call("DELETE", &format!("{url}/{fid}"), Some(&other), None)
        .await;
    assert_ne!(st, StatusCode::OK);
    let (st, _, _) = e
        .call("DELETE", &format!("{url}/{fid}"), Some(&t), None)
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(e.get_json(&t, &url).await, json!([]));
}

/// School id of the logged-in user.
async fn db_school(e: &common::Env, cookie: &str) -> uuid::Uuid {
    let me = e.get_json(cookie, "/api/auth/me").await;
    me["user"]["school_id"].as_str().unwrap().parse().unwrap()
}

#[tokio::test]
async fn test_features_report_plan_tracking() {
    let e = env(d(2026, 10, 1)).await;
    let (st, v, _) = e.call("GET", "/api/meta/features", None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert!(v["plan_tracking"].is_boolean(), "{v}");
    // Phase 22 (D3) / Phase 23: the pupils' module (on in the tests, off in the deploy).
    assert_eq!(v["pupil_module"], true, "{v}");
    assert_eq!(v["pupil_base_url"], "", "{v}");
}

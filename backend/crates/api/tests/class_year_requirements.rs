//! Phase 25 B6 (2026-12-12; the user: "Drop, offer the map"): a primary class moved onto the new
//! text (2026/378) comes without its lessons' requirements, and its plan offers "Przypisz
//! wymagania z nowej podstawy": one job per dział matches the new text's requirements to the
//! lessons as they are - nothing else changes, and a tag the teacher added since stays.

mod common;

use axum::http::StatusCode;
use common::plan::lessons;
use common::{d, env};
use serde_json::{Value, json};
use uuid::Uuid;

fn doc(school_type: &str, version: &str, texts: &[(&str, &str)]) -> String {
    let reqs: Vec<Value> = texts
        .iter()
        .map(|(c, t)| json!({ "code": c, "text": t }))
        .collect();
    json!({ "subject": "polski.iv-vi", "school_type": school_type, "version": version,
        "title": format!("Podstawa (test) - polski {school_type}"),
        "source_url": "https://example.org/sp", "published": "2026-03-20",
        "requirements": reqs })
    .to_string()
}

#[tokio::test]
async fn test_a_moved_plan_gets_the_new_text_s_requirements_on_request() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("cyr1").await;
    let old = doc("sp_2017", "2024-09", &[("1.1", "stara;")]);
    let new = doc("sp", "2026-09", &[("1.1", "nowa;"), ("1.2", "nowa druga;")]);
    for f in [old, new] {
        api::podstawa::import(&e.owner, &f).await.unwrap();
    }
    let mut c = e.get_json(&t, &format!("/api/classes/{class_id}")).await;
    c["school_type"] = json!("sp");
    c["subject"] = json!("polski");
    c["grade"] = json!(5);
    let (st, v, _) = e
        .call(
            "PUT",
            &format!("/api/classes/{class_id}"),
            Some(&t),
            Some(c),
        )
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let pid = e.ready_programme(&t, &class_id, 0).await;
    assert_eq!(
        e.get_json(&t, &format!("/api/classes/{class_id}/programme"))
            .await["requirements_dropped"],
        false
    );

    let moved = e
        .post_json(&t, &format!("/api/classes/{class_id}/next-year"), None)
        .await;
    let nid = moved["id"].as_str().unwrap_or_else(|| panic!("{moved}"));
    let np = e
        .get_json(&t, &format!("/api/classes/{nid}/programme"))
        .await;
    assert_eq!(np["requirements_dropped"], true, "the offer");
    let npid = np["id"].as_str().unwrap().to_string();
    let before = lessons(&e.plan(&t, &npid).await);
    assert!(before.iter().all(|l| l["requirements"] == json!([])));

    // The teacher tags one lesson by hand before asking.
    let first = &before[0];
    let mine = json!([{ "code": "1.2", "text": "nowa druga;", "stage": "check" }]);
    let body = json!({ "topic": first["topic"], "objectives": first["objectives"],
        "activities": first["activities"], "requirements": mine });
    let url = format!("/api/lessons/{}", first["id"].as_str().unwrap());
    e.put_json(&t, &url, body).await;

    let req_url = format!("/api/programmes/{npid}/requirements");
    let queued = e.post_json(&t, &req_url, None).await;
    assert_eq!(queued["requirements_dropped"], false, "{queued}");
    let jobs: Vec<&Value> = queued["jobs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|j| j["stage"] == "requirements")
        .collect();
    let units = np["outline"]["units"].as_array().unwrap().len();
    assert_eq!(jobs.len(), units, "one job per dział: {queued}");
    // Busy while they wait.
    let (st, v, _) = e.call("POST", &req_url, Some(&t), None).await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::BAD_REQUEST, &json!("programme_busy"))
    );

    e.drain().await;
    let after = lessons(&e.plan(&t, &npid).await);
    assert_eq!(after.len(), before.len());
    // The hand-made tag stays; every other lesson has the new text's requirements.
    assert_eq!(after[0]["requirements"], mine);
    for (a, b) in after.iter().zip(&before).skip(1) {
        let reqs = a["requirements"].as_array().unwrap();
        assert!(!reqs.is_empty(), "{a}");
        assert!(
            reqs.iter()
                .all(|r| r["text"] == "nowa;" || r["text"] == "nowa druga;"),
            "{a}"
        );
        for k in [
            "topic",
            "objectives",
            "activities",
            "homework",
            "reading",
            "culture_refs",
        ] {
            assert_eq!(a[k], b[k], "{k} unchanged");
        }
    }
    let view = e
        .get_json(&t, &format!("/api/classes/{nid}/programme"))
        .await;
    assert!(
        view["jobs"]
            .as_array()
            .unwrap()
            .iter()
            .all(|j| j["status"] == "done"),
        "{view}"
    );
    // The old class keeps its plan without an offer.
    let op = e.get_json(&t, &format!("/api/programmes/{pid}/plan")).await;
    assert!(!lessons(&op).is_empty());
}

#[tokio::test]
async fn test_not_now_hides_the_offer_and_no_podstawa_is_refused() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("cyr2").await;
    let pid = e.ready_programme(&t, &class_id, 0).await;
    sqlx::query("UPDATE programmes SET requirements_dropped = true WHERE id = $1")
        .bind(Uuid::parse_str(&pid).unwrap())
        .execute(&e.owner)
        .await
        .unwrap();
    let url = format!("/api/programmes/{pid}/requirements");
    // This class's podstawa is not loaded: nothing to match from.
    let (st, v, _) = e.call("POST", &url, Some(&t), None).await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::BAD_REQUEST, &json!("podstawa_missing"))
    );
    // Loaded, the map is queued; a job that fails brings the offer back.
    let lo = json!({ "subject": "polski", "school_type": "lo", "version": "2024-09",
        "title": "Podstawa (test) - polski lo", "source_url": "https://example.org/lo",
        "published": "2024-06-01", "requirements": [{ "code": "I.1.1", "text": "czyta;" }] });
    api::podstawa::import(&e.owner, &lo.to_string())
        .await
        .unwrap();
    sqlx::query("UPDATE lessons SET requirements = '[]'::jsonb WHERE programme_id = $1")
        .bind(Uuid::parse_str(&pid).unwrap())
        .execute(&e.owner)
        .await
        .unwrap();
    let queued = e.post_json(&t, &url, None).await;
    assert_eq!(queued["requirements_dropped"], false, "{queued}");
    let waiting = queued["jobs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|j| j["stage"] == "requirements" && j["status"] == "queued")
        .count();
    assert!(waiting > 0, "{queued}");
    sqlx::query("UPDATE programmes SET outline = NULL WHERE id = $1")
        .bind(Uuid::parse_str(&pid).unwrap())
        .execute(&e.owner)
        .await
        .unwrap();
    e.drain().await;
    let back: Value =
        sqlx::query_scalar::<_, bool>("SELECT requirements_dropped FROM programmes WHERE id = $1")
            .bind(Uuid::parse_str(&pid).unwrap())
            .fetch_one(&e.owner)
            .await
            .unwrap()
            .into();
    assert_eq!(back, json!(true), "the offer is back after a failed job");
    let (st, v, _) = e.call("DELETE", &url, Some(&t), None).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["requirements_dropped"], false);
    // Another teacher may not.
    let (other, _) = e.polish_class("cyr3").await;
    let (st, _, _) = e.call("DELETE", &url, Some(&other), None).await;
    assert_ne!(st, StatusCode::OK);
}

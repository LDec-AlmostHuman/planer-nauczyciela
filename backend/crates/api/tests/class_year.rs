//! Phase 24 D (Phase 20 revision 2, item 15; the user, 2026-12-11): "Przenieś na nowy rok
//! szkolny". The new class keeps the teacher's work - the plan with the teacher's edits, the
//! studio lessons linked to the plan, the files, the profile's settings - on the next year's
//! calendar; the pupils' side and the plan tracking stay behind. The old class shows a notice
//! until it is archived, removed or kept. Only the class's own teacher may move it.

mod common;

use axum::http::StatusCode;
use common::plan::{id, lessons};
use common::{d, env};
use domain::Role;
use serde_json::{Value, json};
use uuid::Uuid;

fn find<'a>(list: &'a Value, id: &str) -> Option<&'a Value> {
    list.as_array()?.iter().find(|c| c["id"] == id)
}

#[tokio::test]
async fn test_the_new_year_keeps_the_teachers_work_and_leaves_the_pupils() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("ny1").await;
    let class = format!("/api/classes/{class_id}");
    let profile = json!({ "students_count": 28, "lesson_minutes": 45, "equipment": ["projector"],
        "needs_note": "dwie osoby: krótsze polecenia", "profile_kind": "mundurowy" });
    e.put_json(&t, &format!("{class}/profile"), profile).await;
    let pid = e.ready_programme(&t, &class_id, 0).await;
    let ls = lessons(&e.plan(&t, &pid).await);
    // The teacher's edit, a lesson done, a studio lesson from the plan, a shared pack, a file.
    let edit = json!({ "topic": "Inwokacja - moja wersja", "objectives": ["cel"], "activities": "w parach" });
    e.put_json(&t, &format!("/api/lessons/{}", id(&ls[0])), edit)
        .await;
    let done = json!({ "status": "done", "note": "ok" });
    e.put_json(&t, &format!("/api/lessons/{}/status", id(&ls[0])), done)
        .await;
    let from = e
        .post_json(&t, &format!("/api/studio/from-lesson/{}", id(&ls[1])), None)
        .await;
    e.drain().await;
    let pack = e.final_design(&t, &class_id).await;
    e.post_json(&t, &format!("{class}/pupils/code"), None).await;
    let shared = e.post_json(&t, &format!("{pack}/share"), None).await;
    assert!(shared["shared_at"].is_string(), "{shared}");
    let file = b"Inwokacja\nKsi\xc4\x99ga I";
    let (st, _) = e
        .upload_to(&t, &format!("{class}/files"), "rozkład.txt", file, None)
        .await;
    assert_eq!(st, StatusCode::OK);

    let new = e.post_json(&t, &format!("{class}/next-year"), None).await;
    let nid = new["id"]
        .as_str()
        .unwrap_or_else(|| panic!("{new}"))
        .to_string();
    assert_eq!(new["school_year"], "2027/2028");
    assert_eq!((&new["name"], &new["grade"]), (&json!("4A"), &json!(4)));
    // The 2027/2028 calendar of a graduating class in mazowieckie.
    assert_eq!(
        (&new["calendar"]["start"], &new["calendar"]["end"]),
        (&json!("2027-09-01"), &json!("2028-04-28"))
    );
    let p = &new["studio_profile"];
    assert_eq!(
        (&p["students_count"], &p["needs_note"]),
        (&Value::Null, &Value::Null)
    );
    assert_eq!(
        (&p["profile_kind"], &p["lesson_minutes"]),
        (&json!("mundurowy"), &json!(45))
    );
    assert_eq!(new["archived"], false);

    // The plan: the teacher's edit kept, the tracking not, dates of the new year.
    let np = e
        .get_json(&t, &format!("/api/classes/{nid}/programme"))
        .await;
    let npid = np["id"].as_str().unwrap().to_string();
    assert_ne!(npid, pid);
    let nls = lessons(&e.plan(&t, &npid).await);
    assert_eq!(nls.len(), ls.len());
    assert_eq!(
        (&nls[0]["topic"], &nls[0]["edited"]),
        (&json!("Inwokacja - moja wersja"), &json!(true))
    );
    assert!(
        nls.iter().all(|l| l["status"] == "planned"),
        "the tracking stays behind"
    );
    assert!(
        nls[0]["date"].as_str().unwrap() >= "2027-09-01",
        "{}",
        nls[0]
    );

    // The studio lesson follows the copy of its plan lesson (column and request).
    let status = e
        .get_json(&t, &format!("/api/programmes/{npid}/studio"))
        .await;
    let link = status
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["lesson_id"] == nls[1]["id"])
        .unwrap_or_else(|| panic!("{status}"));
    assert_ne!(link["design_id"], from["id"]);
    let copy = e
        .get_json(
            &t,
            &format!(
                "/api/studio/designs/{}",
                link["design_id"].as_str().unwrap()
            ),
        )
        .await;
    assert_eq!(copy["class_id"], json!(nid), "{copy}");
    let input: Value = sqlx::query_scalar("SELECT input FROM lesson_designs WHERE id = $1")
        .bind(Uuid::parse_str(copy["id"].as_str().unwrap()).unwrap())
        .fetch_one(&e.owner)
        .await
        .unwrap();
    assert_eq!(
        (&input["lesson_id"], &input["class_id"]),
        (&nls[1]["id"], &json!(nid))
    );
    // Both studio lessons, the final pack with its materials.
    let copies: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT d.id, d.status FROM lesson_designs d WHERE d.class_id = $1 ORDER BY d.created_at",
    )
    .bind(Uuid::parse_str(&nid).unwrap())
    .fetch_all(&e.owner)
    .await
    .unwrap();
    assert_eq!(copies.len(), 2, "{copies:?}");
    let materials: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM lesson_materials WHERE design_id = $1 AND approved",
    )
    .bind(copies[1].0)
    .fetch_one(&e.owner)
    .await
    .unwrap();
    assert!(materials > 0, "the pack keeps its approved materials");

    // The pupils' side starts empty; the file came along.
    let card = e.get_json(&t, &format!("/api/classes/{nid}/pupils")).await;
    assert!(
        card["code"].is_null() && card["lessons"] == json!([]),
        "{card}"
    );
    let files = e.get_json(&t, &format!("/api/classes/{nid}/files")).await;
    assert_eq!(files.as_array().map(Vec::len), Some(1), "{files}");

    // The old class: unchanged, with the notice; a second move is refused.
    let old = e.get_json(&t, &class).await;
    assert_eq!(
        old["next_year"],
        json!({ "id": nid, "school_year": "2027/2028", "notice": true })
    );
    assert_eq!(lessons(&e.plan(&t, &pid).await)[0]["status"], "done");
    assert!(e.get_json(&t, &format!("{class}/pupils")).await["code"].is_object());
    let (st, v, _) = e
        .call("POST", &format!("{class}/next-year"), Some(&t), None)
        .await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::BAD_REQUEST, &json!("class_moved"))
    );
    // Planer has no calendar for 2028/2029 yet.
    let (st, v, _) = e
        .call(
            "POST",
            &format!("/api/classes/{nid}/next-year"),
            Some(&t),
            None,
        )
        .await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::BAD_REQUEST, &json!("next_year_unknown"))
    );
}

#[tokio::test]
async fn test_the_old_class_notice_and_the_archive() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("ny2").await;
    let url = format!("/api/classes/{class_id}");
    let new = e.post_json(&t, &format!("{url}/next-year"), None).await;
    let nid = new["id"].as_str().unwrap().to_string();
    // "Zostaw".
    let v = e
        .post_json(&t, &format!("{url}/next-year/keep"), None)
        .await;
    assert_eq!(v["next_year"]["notice"], false, "{v}");
    // "Archiwizuj": flagged in the lists, still the teacher's to open and change.
    let v = e
        .put_json(&t, &format!("{url}/archived"), json!({ "archived": true }))
        .await;
    assert_eq!(v["archived"], true);
    let list = e.get_json(&t, "/api/classes").await;
    assert_eq!(
        find(&list, &class_id).map(|c| &c["archived"]),
        Some(&json!(true))
    );
    assert_eq!(
        find(&list, &nid).map(|c| &c["archived"]),
        Some(&json!(false))
    );
    let dash = e.get_json(&t, "/api/dashboard").await;
    assert_eq!(
        find(&dash["items"], &class_id).map(|c| &c["archived"]),
        Some(&json!(true))
    );
    let mut body = e.get_json(&t, &url).await;
    body["name"] = json!("4A (2026)");
    let (st, v, _) = e.call("PUT", &url, Some(&t), Some(body)).await;
    assert_eq!((st, &v["name"]), (StatusCode::OK, &json!("4A (2026)")));
    let v = e
        .put_json(&t, &format!("{url}/archived"), json!({ "archived": false }))
        .await;
    assert_eq!(v["archived"], false);
    // Removing the new class clears the link, so the old one can be moved again.
    let (st, _, _) = e
        .call("DELETE", &format!("/api/classes/{nid}"), Some(&t), None)
        .await;
    assert!(st.is_success(), "{st}");
    assert!(e.get_json(&t, &url).await["next_year"].is_null());
    let again = e.post_json(&t, &format!("{url}/next-year"), None).await;
    assert_eq!(again["school_year"], "2027/2028", "{again}");
    assert_eq!(e.get_json(&t, &url).await["next_year"]["notice"], true);
}

#[tokio::test]
async fn test_only_the_classs_teacher_moves_or_archives_it() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("ny3").await;
    let (other_school, _) = e.polish_class("ny3b").await;
    let admin = e.login("admin@ny3.pl", "admin-password-1").await;
    let school: Uuid = sqlx::query_scalar("SELECT school_id FROM classes WHERE id = $1")
        .bind(Uuid::parse_str(&class_id).unwrap())
        .fetch_one(&e.owner)
        .await
        .unwrap();
    let pw = e.user(school, "jan@ny3.pl", Role::Teacher).await;
    let colleague = e.login("jan@ny3.pl", &pw).await;
    let url = format!("/api/classes/{class_id}");
    let calls = [
        ("POST", format!("{url}/next-year"), None),
        ("POST", format!("{url}/next-year/keep"), None),
        (
            "PUT",
            format!("{url}/archived"),
            Some(json!({ "archived": true })),
        ),
    ];
    for (who, cookie, expected) in [
        ("another school", &other_school, StatusCode::NOT_FOUND),
        ("a colleague", &colleague, StatusCode::NOT_FOUND),
        ("the school admin", &admin, StatusCode::FORBIDDEN),
    ] {
        for (method, uri, body) in &calls {
            let (st, v, _) = e.call(method, uri, Some(cookie), body.clone()).await;
            assert_eq!(st, expected, "{who}: {method} {uri} {v}");
        }
    }
    let v = e.get_json(&t, &url).await;
    assert!(v["next_year"].is_null() && v["archived"] == false, "{v}");
    let classes: i64 = sqlx::query_scalar("SELECT count(*) FROM classes WHERE school_id = $1")
        .bind(school)
        .fetch_one(&e.owner)
        .await
        .unwrap();
    assert_eq!(classes, 1);
}

#[tokio::test]
async fn test_a_class_waits_for_the_assistant_before_it_moves() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("ny4").await;
    let url = format!("/api/classes/{class_id}");
    let body = json!({ "prompt": "Plan roku", "reserve": 0 });
    e.post_json(&t, &format!("{url}/programme"), Some(body))
        .await;
    let (st, v, _) = e
        .call("POST", &format!("{url}/next-year"), Some(&t), None)
        .await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::BAD_REQUEST, &json!("class_busy"))
    );
    e.drain().await;
    // The outline waiting for approval comes along as it is.
    let new = e.post_json(&t, &format!("{url}/next-year"), None).await;
    let nid = new["id"].as_str().unwrap_or_else(|| panic!("{new}"));
    let np = e
        .get_json(&t, &format!("/api/classes/{nid}/programme"))
        .await;
    assert_eq!(np["status"], "outline_ready", "{np}");
    assert!(
        np["outline"]["units"]
            .as_array()
            .is_some_and(|u| !u.is_empty())
    );
}

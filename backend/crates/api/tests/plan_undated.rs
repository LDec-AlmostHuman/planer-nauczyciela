//! Phase 22 (C2, the pilot teacher's prototype: a class is "Liczba godzin w semestrze", with no timetable): a
//! rozkład in hours for a class without lessons in its calendar. Its lessons have numbers only;
//! a timetable added later puts them on dates, and what the calendar has no room for is counted.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use common::plan::{id, lessons};
use common::{Env, d, env};
use domain::Role;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

/// A teacher and the class body with `week` lessons per weekday (zeros: no timetable).
async fn teacher(e: &Env, prefix: &str) -> (String, Value) {
    let (school, pw) = e
        .school(
            &format!("Technikum {prefix}"),
            &format!("admin@{prefix}.pl"),
        )
        .await;
    let admin = e.login(&format!("admin@{prefix}.pl"), &pw).await;
    e.licence(school, &admin).await;
    let email = format!("anna@{prefix}.pl");
    let t = e
        .login(&email, &e.user(school, &email, Role::Teacher).await)
        .await;
    let req = json!({ "school_year": "2026/2027", "voivodeship": "mazowieckie", "cohort": "sep", "graduating": false });
    let (_, def, _) = e
        .call("POST", "/api/calendar/defaults", Some(&t), Some(req))
        .await;
    let body = json!({
        "name": "III technik reklamy", "subject": "marketing_reklama", "school_type": "technikum",
        "study_form": "dzienna", "grade": 3, "voivodeship": "mazowieckie", "school_year": "2026/2027",
        "cohort": "sep", "graduating": false,
        "calendar": { "start": def["start"], "end": def["end"], "breaks": def["breaks"],
                      "pattern": { "type": "weekly", "per_weekday": [0, 0, 0, 0, 0, 0, 0] } }
    });
    (t, body)
}

fn week(body: &Value, per_weekday: [u8; 7]) -> Value {
    let mut b = body.clone();
    b["calendar"]["pattern"]["per_weekday"] = json!(per_weekday);
    b
}

async fn bytes(e: &Env, cookie: &str, uri: &str) -> (StatusCode, Vec<u8>) {
    let req = Request::builder()
        .uri(uri)
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();
    let res = e.router.clone().oneshot(req).await.unwrap();
    let st = res.status();
    (
        st,
        res.into_body().collect().await.unwrap().to_bytes().to_vec(),
    )
}

#[tokio::test]
async fn test_a_plan_in_hours_then_the_timetable_gives_dates() {
    let e = env(d(2026, 10, 1)).await;
    let (t, body) = teacher(&e, "pu1").await;
    let (st, class, _) = e
        .call("POST", "/api/classes", Some(&t), Some(body.clone()))
        .await;
    assert_eq!(st, StatusCode::OK, "{class}");
    let cid = class["id"].as_str().unwrap();
    let url = format!("/api/classes/{cid}/programme");
    let sem = e.get_json(&t, &format!("{url}/semesters")).await;
    assert_eq!(
        sem[1]["lessons"], 0,
        "no timetable: no lessons in the calendar"
    );

    let scope = |hours: Option<u32>| {
        let mut b = json!({ "semester": "I", "scope": "Strategia komunikacji marki" });
        if let Some(h) = hours {
            b["hours"] = json!(h);
        }
        b
    };
    // The hours are asked for; within 1..=400.
    for (bad, code) in [
        (None, "calendar_no_lessons"),
        (Some(0), "calendar_no_lessons"),
        (Some(401), "calendar_no_lessons"),
    ] {
        let err = e.post_json(&t, &url, Some(scope(bad))).await;
        assert_eq!(err["error"], code, "{bad:?}");
    }
    let p = e.post_json(&t, &url, Some(scope(Some(12)))).await;
    assert_eq!(p["dated"], false, "{p}");
    assert_eq!(p["total_slots"], 12);
    assert_eq!(p["hours"], 12);
    assert_eq!(p["reserve"], 0);
    assert!(
        p["prompt"]
            .as_str()
            .unwrap()
            .contains("Liczba godzin lekcyjnych: 12")
    );
    let pid = p["id"].as_str().unwrap().to_string();
    e.drain().await;
    let p = e.get_json(&t, &url).await;
    assert_eq!(p["status"], "outline_ready", "{p}");
    let sum: u64 = p["outline"]["units"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| u["lessons"].as_u64().unwrap())
        .sum();
    assert_eq!(sum, 12, "the outline fills the hours");
    e.post_json(&t, &format!("/api/programmes/{pid}/approve"), None)
        .await;
    e.drain().await;

    // Lessons by number, without dates.
    let s = e.plan(&t, &pid).await;
    let ls = lessons(&s);
    assert_eq!(ls.len(), 12, "{s}");
    assert!(
        ls.iter()
            .all(|l| l["date"].is_null() && l["period_index"] == 0)
    );
    assert_eq!(s["plan"]["dated"], false);
    assert_eq!(
        (s["plan"]["slots"].as_u64(), s["plan"]["free"].as_u64()),
        (Some(12), Some(0))
    );
    // What needs a date waits for the timetable; a status works by number.
    let err = e
        .post_json(&t, &format!("/api/lessons/{}/postpone", id(&ls[1])), None)
        .await;
    assert_eq!(err["error"], "plan_no_dates");
    let (st, _, _) = e
        .call(
            "PUT",
            &format!("/api/lessons/{}/status", id(&ls[0])),
            Some(&t),
            Some(json!({ "status": "done" })),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let (st, ics) = bytes(&e, &t, &format!("/api/programmes/{pid}/export/lekcje.ics")).await;
    assert_eq!(st, StatusCode::OK);
    assert!(!String::from_utf8(ics).unwrap().contains("BEGIN:VEVENT"));
    for name in ["rozklad.docx", "rozklad-szczegolowy.pdf", "konspekty.docx"] {
        let (st, _) = bytes(&e, &t, &format!("/api/programmes/{pid}/export/{name}")).await;
        assert_eq!(st, StatusCode::OK, "{name}");
    }

    // A timetable with fewer lessons than the plan: those that fit get dates, the rest are counted.
    let (st, _, _) = e
        .call(
            "PUT",
            &format!("/api/classes/{cid}"),
            Some(&t),
            Some(week(&body, [0, 0, 0, 0, 0, 0, 0])),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let short = week(&body, [1, 0, 0, 0, 0, 0, 0]);
    let mut few = short.clone();
    // Only October: four or five Mondays.
    few["calendar"]["end"] = json!("2026-10-31");
    e.call("PUT", &format!("/api/classes/{cid}"), Some(&t), Some(few))
        .await;
    let s = e.plan(&t, &pid).await;
    let ls = lessons(&s);
    let undated = ls.iter().filter(|l| l["date"].is_null()).count();
    assert_eq!(s["plan"]["dated"], true, "{s}");
    assert!(undated > 0 && undated < 12, "{undated}");
    assert_eq!(s["plan"]["beyond"].as_u64(), Some(undated as u64));
    assert_eq!(ls[0]["status"], "done", "statuses stay");

    // The full timetable: every lesson on a date, in order, and postponing works.
    e.call(
        "PUT",
        &format!("/api/classes/{cid}"),
        Some(&t),
        Some(week(&body, [1, 1, 0, 1, 1, 0, 0])),
    )
    .await;
    let s = e.plan(&t, &pid).await;
    let ls = lessons(&s);
    let dates: Vec<&str> = ls.iter().map(|l| l["date"].as_str().unwrap()).collect();
    assert!(dates.windows(2).all(|w| w[0] < w[1]), "{dates:?}");
    assert!(ls.iter().all(|l| l["period_index"].as_u64().unwrap() > 0));
    assert_eq!(s["plan"]["beyond"], 0);
    assert!(
        s["plan"]["free"].as_u64().unwrap() > 0,
        "the semester has more lessons"
    );
    let s = e
        .post_json(&t, &format!("/api/lessons/{}/postpone", id(&ls[3])), None)
        .await;
    assert_eq!(s["plan"]["lost"].as_array().unwrap().len(), 1, "{s}");
}

#[tokio::test]
async fn test_an_imported_rozklad_without_a_timetable() {
    let e = env(d(2026, 10, 1)).await;
    let (t, body) = teacher(&e, "pu2").await;
    let (_, class, _) = e.call("POST", "/api/classes", Some(&t), Some(body)).await;
    let cid = class["id"].as_str().unwrap();
    let p = e
        .post_json(
            &t,
            &format!("/api/classes/{cid}/programme/import"),
            Some(json!({ "topics": ["Lekcja 1", "Lekcja 2", "Sprawdzian"] })),
        )
        .await;
    assert_eq!(
        (p["dated"].as_bool(), p["hours"].as_u64()),
        (Some(false), Some(3)),
        "{p}"
    );
    let s = e.plan(&t, p["id"].as_str().unwrap()).await;
    assert_eq!(lessons(&s).len(), 3);
    assert!(lessons(&s).iter().all(|l| l["date"].is_null()));
}

/// 2026-12-11: a calendar shortened after the import leaves lessons without a date ("beyond");
/// the AI fill stopped at the calendar's end, so those lessons kept their topic only. Now they
/// are filled too and stay without a date, as `domain::plan::slots::lay` places them.
#[tokio::test]
async fn test_lessons_beyond_the_calendar_are_filled_too() {
    let e = env(d(2026, 10, 1)).await;
    let (t, body) = teacher(&e, "pu3").await;
    let mondays = week(&body, [1, 0, 0, 0, 0, 0, 0]);
    let (_, class, _) = e
        .call("POST", "/api/classes", Some(&t), Some(mondays.clone()))
        .await;
    let cid = class["id"].as_str().unwrap();
    let topics: Vec<String> = (1..=7).map(|i| format!("Temat {i}")).collect();
    let p = e
        .post_json(
            &t,
            &format!("/api/classes/{cid}/programme/import"),
            Some(json!({ "topics": topics })),
        )
        .await;
    let pid = p["id"].as_str().unwrap().to_string();
    // September only: four Mondays for seven lessons.
    let mut short = mondays;
    short["calendar"]["end"] = json!("2026-09-30");
    let (st, _, _) = e
        .call("PUT", &format!("/api/classes/{cid}"), Some(&t), Some(short))
        .await;
    assert_eq!(st, StatusCode::OK);
    let beyond = e.plan(&t, &pid).await["plan"]["beyond"].as_u64().unwrap();
    assert!(beyond > 0, "some lessons have no date");

    e.post_json(&t, &format!("/api/programmes/{pid}/fill"), None)
        .await;
    e.drain().await;
    let s = e.plan(&t, &pid).await;
    let ls = lessons(&s);
    assert_eq!(ls.len(), 7);
    for l in &ls {
        assert!(
            l["objectives"].as_array().is_some_and(|o| !o.is_empty()),
            "{l}"
        );
    }
    assert_eq!(s["plan"]["beyond"].as_u64(), Some(beyond), "still undated");
    assert_eq!(ls[6]["topic"], "Temat 7");
}

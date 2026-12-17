//! Phase 21 (plan I, the pilot teacher: "Utwórz nowy rozkład - ... Semestr, Łączna liczba godzin, Zakres
//! materiału, Dodatkowe założenia"): a plan for one semester made from the teacher's scope.

mod common;

use common::plan::lessons;
use common::{d, env};
use serde_json::{Value, json};

#[tokio::test]
async fn test_semester_plan_from_scope() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("ps1").await;
    let url = format!("/api/classes/{class_id}/programme");
    // The whole year and both semesters, with their dates and lessons.
    let sem = e.get_json(&t, &format!("{url}/semesters")).await;
    let sem = sem.as_array().unwrap();
    let codes: Vec<&str> = sem.iter().map(|s| s["code"].as_str().unwrap()).collect();
    assert_eq!(codes, ["year", "I", "II"]);
    let n = |i: usize| sem[i]["lessons"].as_u64().unwrap();
    assert_eq!(n(1) + n(2), n(0), "the semesters split the year");
    assert!(n(1) > 4 && n(2) > 4);
    let second_from = sem[2]["from"].as_str().unwrap().to_string();

    let body = |v: Value| {
        let mut b = json!({ "semester": "I", "scope": "Strategia komunikacji marki, badania marketingowe",
            "assumptions": "Dużo pracy w grupach." });
        b.as_object_mut()
            .unwrap()
            .extend(v.as_object().unwrap().clone());
        b
    };
    for (bad, code) in [
        (json!({ "hours": n(1) + 1 }), "invalid_hours"),
        (json!({ "hours": 0 }), "invalid_hours"),
        (json!({ "scope": "  " }), "invalid_scope"),
        (json!({ "semester": "III" }), "invalid_semester"),
    ] {
        let err = e.post_json(&t, &url, Some(body(bad))).await;
        assert_eq!(err["error"], code);
    }
    let hours = n(1) - 2;
    let p = e
        .post_json(&t, &url, Some(body(json!({ "hours": hours }))))
        .await;
    assert_eq!(p["semester"], "I", "{p}");
    assert_eq!(p["reserve"], 2, "the rest of the semester stays free");
    assert_eq!(p["total_slots"].as_u64(), Some(n(1)));
    assert_eq!(
        p["brief"]["scope"],
        "Strategia komunikacji marki, badania marketingowe"
    );
    let prompt = p["prompt"].as_str().unwrap();
    assert!(
        prompt.contains("semestr I") && prompt.contains("Dużo pracy w grupach."),
        "{prompt}"
    );
    let pid = p["id"].as_str().unwrap().to_string();
    e.drain().await;
    let p = e.get_json(&t, &url).await;
    let sum: u64 = p["outline"]["units"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| u["lessons"].as_u64().unwrap())
        .sum();
    assert_eq!(sum, hours, "the outline adds up to the hours");

    // "Utwórz ponownie" keeps the semester, the scope and the hours.
    let again = e
        .post_json(
            &t,
            &format!("/api/programmes/{pid}/regenerate-outline"),
            None,
        )
        .await;
    assert_eq!(
        (again["semester"].clone(), again["reserve"].clone()),
        (json!("I"), json!(2))
    );
    e.drain().await;

    e.post_json(&t, &format!("/api/programmes/{pid}/approve"), None)
        .await;
    e.drain().await;
    let s = e.plan(&t, &pid).await;
    assert_eq!(s["plan"]["slots"].as_u64(), Some(n(1)));
    assert_eq!(s["plan"]["free"], 2);
    let ls = lessons(&s);
    assert_eq!(ls.len() as u64, hours);
    assert!(
        ls.iter()
            .all(|l| l["date"].as_str().unwrap() < second_from.as_str()),
        "every lesson in semester I"
    );
}

#[tokio::test]
async fn test_semester_two_plan_starts_in_february() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("ps2").await;
    let url = format!("/api/classes/{class_id}/programme");
    let sem = e.get_json(&t, &format!("{url}/semesters")).await;
    let second = sem[2].clone();
    // No hours: every lesson of the semester.
    let p = e
        .post_json(
            &t,
            &url,
            Some(json!({ "semester": "II", "scope": "Planowanie kampanii, zasięgi i koszty reklamy" })),
        )
        .await;
    assert_eq!(
        (p["semester"].clone(), p["reserve"].clone()),
        (json!("II"), json!(0)),
        "{p}"
    );
    let pid = p["id"].as_str().unwrap().to_string();
    e.drain().await;
    e.post_json(&t, &format!("/api/programmes/{pid}/approve"), None)
        .await;
    e.drain().await;
    let ls = lessons(&e.plan(&t, &pid).await);
    assert_eq!(ls.len() as u64, second["lessons"].as_u64().unwrap());
    let from = second["from"].as_str().unwrap();
    assert!(
        ls.iter().all(|l| l["date"].as_str().unwrap() >= from),
        "from {from}"
    );
    // The first lesson is at the start of semester II, not of the year (after the ferie when
    // they fall in February - 1-14 February for this class).
    assert!(
        ls[0]["date"].as_str().unwrap() < "2027-03-01",
        "{}",
        ls[0]["date"]
    );
}

/// Phase 22 (2026-12-10): a class whose calendar ends before February (the demo 4A, a September
/// block) has no semester II - the form showed "1.02.2027 - 9.10.2026" - and semester I ends
/// with the calendar.
#[tokio::test]
async fn test_a_calendar_ending_in_october_offers_no_semester_two() {
    let e = env(d(2026, 10, 1)).await;
    let (t, _) = e.polish_class("ps3").await;
    let req = json!({ "school_year": "2026/2027", "voivodeship": "mazowieckie", "cohort": "sep", "graduating": true });
    let (_, def, _) = e
        .call("POST", "/api/calendar/defaults", Some(&t), Some(req))
        .await;
    let body = json!({
        "name": "4B", "subject": "polski", "school_type": "lo", "study_form": "dzienna",
        "grade": 4, "voivodeship": "mazowieckie", "school_year": "2026/2027",
        "cohort": "sep", "graduating": true,
        "calendar": { "start": def["start"], "end": "2026-10-09", "breaks": def["breaks"],
                      "pattern": { "type": "weekly", "per_weekday": [1, 1, 0, 1, 1, 0, 0] } }
    });
    let (_, class, _) = e.call("POST", "/api/classes", Some(&t), Some(body)).await;
    let url = format!("/api/classes/{}/programme", class["id"].as_str().unwrap());
    let sem = e.get_json(&t, &format!("{url}/semesters")).await;
    let sem = sem.as_array().unwrap();
    let codes: Vec<&str> = sem.iter().map(|s| s["code"].as_str().unwrap()).collect();
    assert_eq!(codes, ["year", "I"]);
    assert_eq!(
        sem[1]["to"], "2026-10-09",
        "semester I ends with the calendar"
    );
    assert_eq!(sem[1]["lessons"], sem[0]["lessons"]);
    let err = e
        .post_json(
            &t,
            &url,
            Some(json!({ "semester": "II", "scope": "Romantyzm", "hours": 4 })),
        )
        .await;
    assert_eq!(err["error"], "invalid_semester");
}

/// 2026-12-11: a plan made from fewer hours than the semester has lessons keeps the rest free as
/// its reserve - more than the quarter a prompt plan may keep - and the outline editor can still
/// change it (it refused any value above the quarter, the stored one included).
#[tokio::test]
async fn test_the_reserve_hours_leave_can_be_changed_in_the_editor() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("ps4").await;
    let url = format!("/api/classes/{class_id}/programme");
    let sem = e.get_json(&t, &format!("{url}/semesters")).await;
    let slots = sem[1]["lessons"].as_u64().unwrap();
    let hours = slots / 2;
    let p = e
        .post_json(
            &t,
            &url,
            Some(json!({ "semester": "I", "scope": "Romantyzm", "hours": hours })),
        )
        .await;
    let reserve = slots - hours;
    assert!(reserve > slots / 4, "{slots} lessons, {hours} hours");
    assert_eq!(p["reserve"].as_u64(), Some(reserve), "{p}");
    assert_eq!(p["reserve_max"].as_u64(), Some(slots - 1));
    let pid = p["id"].as_str().unwrap().to_string();
    e.drain().await;

    let reserve_url = format!("/api/programmes/{pid}/reserve");
    let p = e
        .put_json(&t, &reserve_url, json!({ "reserve": reserve - 1 }))
        .await;
    let sum: u64 = p["outline"]["units"]
        .as_array()
        .unwrap_or_else(|| panic!("{p}"))
        .iter()
        .map(|u| u["lessons"].as_u64().unwrap())
        .sum();
    assert_eq!(sum, hours + 1, "one hour more");
    let err = e
        .put_json(&t, &reserve_url, json!({ "reserve": slots }))
        .await;
    assert_eq!(err["error"], "invalid_reserve", "at least one lesson stays");
}

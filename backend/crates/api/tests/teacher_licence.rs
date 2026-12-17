//! Phase 24 E (Phase 20 revision 2, item 18; the user, 2026-12-11): the individual teacher
//! licence - bought by a teacher from their own budget, up to two users (e.g. a couple who both
//! teach), each a teacher and an admin, each seeing only their own classes - and the class's
//! "Szkoła", printed on its documents in place of the licence's name.

mod common;

use axum::http::StatusCode;
use common::{Env, d, env};
use licence::LicenceHolder;
use serde_json::{Value, json};
use std::io::Read;

/// A class of the teacher; returns its id.
async fn class(e: &Env, cookie: &str, name: &str, school: Option<&str>) -> String {
    let req = json!({ "school_year": "2026/2027", "voivodeship": "mazowieckie", "cohort": "sep" });
    let (_, def, _) = e
        .call("POST", "/api/calendar/defaults", Some(cookie), Some(req))
        .await;
    let body = json!({
        "name": name, "subject": "polski", "school_type": "lo", "study_form": "dzienna",
        "grade": 2, "voivodeship": "mazowieckie", "school_year": "2026/2027", "cohort": "sep",
        "school_name": school,
        "calendar": { "start": def["start"], "end": def["end"], "breaks": def["breaks"],
                      "pattern": { "type": "weekly", "per_weekday": [1, 0, 1, 0, 0, 0, 0] } }
    });
    let (st, v, _) = e
        .call("POST", "/api/classes", Some(cookie), Some(body))
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    v["id"].as_str().unwrap().to_string()
}

/// Log in with a temporary password and set a new one.
async fn first_login(e: &Env, email: &str, temp: &str) -> String {
    let cookie = e.login(email, temp).await;
    let req = json!({ "current": temp, "new": "nowe-haslo-123" });
    let (st, _, _) = e
        .call("POST", "/api/auth/password", Some(&cookie), Some(req))
        .await;
    assert!(st.is_success(), "{st}");
    e.login(email, "nowe-haslo-123").await
}

fn names(list: &Value) -> Vec<String> {
    let mut v: Vec<String> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap_or_default().to_string())
        .collect();
    v.sort();
    v
}

#[tokio::test]
async fn test_an_individual_licence_has_two_admins_each_with_their_own_classes() {
    let e = env(d(2026, 10, 1)).await;
    let (school, pw) = e.school("Jan Kowalski", "jan@kowalscy.pl").await;
    let jan = e.login("jan@kowalscy.pl", &pw).await;
    let code = e.code_as(
        school,
        d(2026, 9, 1),
        d(2027, 6, 25),
        2,
        LicenceHolder::Teacher,
    );
    let (st, v, _) = e
        .call(
            "POST",
            "/api/licence",
            Some(&jan),
            Some(json!({ "code": code })),
        )
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let lic = e.get_json(&jan, "/api/licence").await;
    assert_eq!(lic["licences"][0]["holder"], "teacher", "{lic}");
    let me = e.get_json(&jan, "/api/auth/me").await;
    assert_eq!(me["licence"]["holder"], "teacher", "{me}");

    // The second person is a teacher and an admin, whatever role the form asked for.
    let req = json!({ "email": "ewa@kowalscy.pl", "full_name": "Ewa Kowalska", "role": "teacher" });
    let (st, v, _) = e
        .call("POST", "/api/admin/users", Some(&jan), Some(req))
        .await;
    assert_eq!(
        (st, &v["user"]["role"]),
        (StatusCode::OK, &json!("school_admin")),
        "{v}"
    );
    let ewa = first_login(
        &e,
        "ewa@kowalscy.pl",
        v["temporary_password"].as_str().unwrap(),
    )
    .await;
    // A third account is over the limit - an admin counts too.
    let req = json!({ "email": "ola@kowalscy.pl", "full_name": "Ola", "role": "school_admin" });
    let (st, v, _) = e
        .call("POST", "/api/admin/users", Some(&ewa), Some(req))
        .await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::BAD_REQUEST, &json!("teacher_limit_reached"))
    );

    // Each sees only their own classes, in the lists and by address.
    let jans = class(&e, &jan, "2A", Some("Liceum nr 1 w Kielcach")).await;
    let ewas = class(&e, &ewa, "3B", Some("Technikum nr 2 w Radomiu")).await;
    assert_eq!(names(&e.get_json(&jan, "/api/classes").await), ["2A"]);
    assert_eq!(names(&e.get_json(&ewa, "/api/classes").await), ["3B"]);
    let dash = e.get_json(&jan, "/api/dashboard").await;
    assert_eq!(dash["items"].as_array().map(Vec::len), Some(1), "{dash}");
    let (st, _, _) = e
        .call("GET", &format!("/api/classes/{ewas}"), Some(&jan), None)
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, v, _) = e
        .call("GET", &format!("/api/classes/{jans}"), Some(&jan), None)
        .await;
    assert_eq!(
        (st, &v["school_name"]),
        (StatusCode::OK, &json!("Liceum nr 1 w Kielcach"))
    );
}

#[tokio::test]
async fn test_a_school_admin_still_sees_the_whole_school() {
    let e = env(d(2026, 10, 1)).await;
    let (teacher, class_id) = e.polish_class("tl2").await;
    let admin = e.login("admin@tl2.pl", "admin-password-1").await;
    let me = e.get_json(&admin, "/api/auth/me").await;
    assert_eq!(me["licence"]["holder"], "school");
    assert_eq!(names(&e.get_json(&admin, "/api/classes").await), ["4A"]);
    let (st, _, _) = e
        .call(
            "GET",
            &format!("/api/classes/{class_id}"),
            Some(&admin),
            None,
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    // A school licence keeps the roles as chosen.
    let req = json!({ "email": "jan@tl2.pl", "full_name": "Jan", "role": "teacher" });
    let v = e.post_json(&admin, "/api/admin/users", Some(req)).await;
    assert_eq!(v["user"]["role"], "teacher", "{v}");
    assert_eq!(names(&e.get_json(&teacher, "/api/classes").await), ["4A"]);
}

fn docx_text(bytes: &[u8]) -> String {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut out = String::new();
    for i in 0..z.len() {
        let mut f = z.by_index(i).unwrap();
        if f.name().starts_with("word/") && f.name().ends_with(".xml") {
            f.read_to_string(&mut out).unwrap();
        }
    }
    out
}

#[tokio::test]
async fn test_the_classs_school_is_printed_in_place_of_the_licences_name() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("tl3").await;
    let url = format!("/api/classes/{class_id}");
    let mut body = e.get_json(&t, &url).await;
    for bad in [json!("x".repeat(121)), json!("Liceum\nnr 1"), json!("  ")] {
        body["school_name"] = bad;
        let (st, v, _) = e.call("PUT", &url, Some(&t), Some(body.clone())).await;
        assert_eq!(
            (st, &v["error"]),
            (StatusCode::BAD_REQUEST, &json!("invalid_class"))
        );
    }
    body["school_name"] = json!("Zespół Szkół nr 1 w Kielcach");
    let (st, v, _) = e.call("PUT", &url, Some(&t), Some(body)).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let list = e.get_json(&t, "/api/classes").await;
    assert_eq!(list[0]["school_name"], "Zespół Szkół nr 1 w Kielcach");

    let pid = e.ready_programme(&t, &class_id, 0).await;
    let (st, _, bytes) = e
        .bytes(&t, &format!("/api/programmes/{pid}/export/rozklad.docx"))
        .await;
    assert_eq!(st, StatusCode::OK);
    // The documents' Polish typography puts no-break spaces after "nr" and "w".
    let text = docx_text(&bytes).replace('\u{a0}', " ");
    assert!(
        text.contains("Zespół Szkół nr 1 w Kielcach | Klasa 4A, "),
        "the rozkład header"
    );
    assert!(
        text.contains("Zespół Szkół nr 1 w Kielcach | rok szkolny"),
        "the footer names the class's school"
    );
    assert!(!text.contains("Szkoła testowa"), "not the licence's name");
    // The detailed rozkład: the shared class line.
    let (st, _, bytes) = e
        .bytes(
            &t,
            &format!("/api/programmes/{pid}/export/rozklad-szczegolowy.docx"),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let text = docx_text(&bytes).replace('\u{a0}', " ");
    assert!(
        text.contains("Zespół Szkół nr 1 w Kielcach | Klasa 4A ("),
        "the class line"
    );
}

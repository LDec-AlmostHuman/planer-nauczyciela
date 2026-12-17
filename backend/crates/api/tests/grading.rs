//! Phase 12 grading (CR-02): admin-only scale with continuous thresholds, assessments, entries
//! with states (missing data is never a number), summary, CSV, quiz import. No AI involved.

mod common;

use common::{d, env};
use serde_json::{Value, json};

fn entry(id: &Value, state: &str, points: Option<f64>) -> Value {
    json!({ "student_id": id, "state": state, "points": points })
}

#[tokio::test]
async fn test_scale_assessments_entries_summary() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("g1").await;
    let admin = e.login("admin@g1.pl", "admin-password-1").await;
    assert_eq!(e.get_json(&t, "/api/grading/scale").await, Value::Null);
    let tpl = e.get_json(&t, "/api/grading/templates").await[0].clone();
    assert_eq!(
        e.put_json(&t, "/api/grading/scale", tpl.clone()).await["error"],
        "forbidden"
    );
    let mut gap = tpl.clone();
    gap["thresholds"][0]["from"] = json!(10);
    assert_eq!(
        e.put_json(&admin, "/api/grading/scale", gap).await["error"],
        "invalid_scale"
    );
    assert!(
        e.put_json(&admin, "/api/grading/scale", tpl).await["name"].is_string(),
        "the admin saves the scale"
    );

    let roster = format!("/api/classes/{class_id}/students");
    for n in ["Anna", "Bartek", "Celina"] {
        e.post_json(&t, &roster, Some(json!({ "name": n }))).await;
    }
    let s = e.get_json(&t, &roster).await;
    let (a, b, c) = (&s[0]["id"], &s[1]["id"], &s[2]["id"]);
    let def = json!({ "title": "Kartkówka 1", "date": "2026-10-01", "category": "kartkowka", "area": "knowledge", "kind": "points", "max_points": 20, "weight": 2 });
    let k = e
        .post_json(
            &t,
            &format!("/api/classes/{class_id}/assessments"),
            Some(def),
        )
        .await;
    let aid = k["id"].as_str().unwrap();
    let put = |entries: Value| json!({ "entries": entries });
    let bad = e
        .put_json(
            &t,
            &format!("/api/assessments/{aid}/entries"),
            put(json!([entry(b, "absent", Some(0.0))])),
        )
        .await;
    assert_eq!(bad["error"], "invalid_entry", "absent cannot carry points");
    let k = e
        .put_json(
            &t,
            &format!("/api/assessments/{aid}/entries"),
            put(json!([
                entry(a, "value", Some(9.0)),
                entry(b, "absent", None),
                entry(c, "value", Some(20.0))
            ])),
        )
        .await;
    let res = |id: &Value| {
        k["entries"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["student_id"] == *id)
            .unwrap()
            .clone()
    };
    assert_eq!(
        (res(a)["percent"].clone(), res(a)["result"].clone()),
        (json!(45.0), json!("dopuszczający"))
    );
    assert_eq!(
        (res(b)["percent"].clone(), res(b)["result"].clone()),
        (Value::Null, Value::Null)
    );
    assert_eq!(res(c)["result"], "celujący");
    let (other, _) = e.polish_class("g2").await;
    let foreign = e.get_json(&other, "/api/meta/features").await;
    assert_eq!(foreign["grading"], true);

    let obs = json!({ "title": "Udział w debacie", "date": "2026-10-02", "category": "aktywnosc", "area": "participation", "kind": "criterion",
        "levels": ["słucha", "zabiera głos", "argumentuje"] });
    let o = e
        .post_json(
            &t,
            &format!("/api/classes/{class_id}/assessments"),
            Some(obs),
        )
        .await;
    let oid = o["id"].as_str().unwrap();
    e.put_json(
        &t,
        &format!("/api/assessments/{oid}/entries"),
        put(json!([{ "student_id": a, "state": "value", "level": 3 }])),
    )
    .await;

    let g = e
        .get_json(&t, &format!("/api/classes/{class_id}/grades"))
        .await;
    let st = |id: &Value| {
        g["students"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["id"] == *id)
            .unwrap()
            .clone()
    };
    assert_eq!(
        (
            st(a)["knowledge"]["average"].clone(),
            st(a)["participation"][0]["result"].clone()
        ),
        (json!(2.0), json!("argumentuje"))
    );
    assert_eq!(
        (
            st(b)["knowledge"]["graded"].clone(),
            st(b)["knowledge"]["missing"].clone()
        ),
        (json!(0), json!(1))
    );
    let (_, ct, csv) = e
        .bytes(&t, &format!("/api/classes/{class_id}/grades.csv"))
        .await;
    let csv = String::from_utf8(csv).unwrap();
    assert!(
        ct.starts_with("text/csv")
            && csv.starts_with('\u{feff}')
            && csv.contains("Brak danych")
            && csv.contains("\"2,00\""),
        "{csv}"
    );

    let url = e.ready_design(&t, &class_id).await;
    let did = url.rsplit('/').next().unwrap();
    let q = e
        .post_json(
            &t,
            &format!("/api/classes/{class_id}/assessments/from-design/{did}"),
            None,
        )
        .await;
    assert_eq!(
        (
            q["kind"].clone(),
            q["max_points"].clone(),
            q["design_id"].as_str()
        ),
        (json!("points"), json!(2.0), Some(did))
    );
}

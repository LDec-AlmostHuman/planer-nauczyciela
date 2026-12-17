//! Phase 23 Stage 2, step H5: the teacher's review - the works by register number, the
//! assistant's draft (a model, or the teacher's own chat by copy and paste) fitted to the tasks,
//! the grade saved, returned and taken back, what the pupil then sees, and the CSV.

mod common;

use axum::http::StatusCode;
use common::homework::{EXAM, class, given, sign_in};
use common::{d, env};
use serde_json::json;

#[tokio::test]
async fn test_the_teacher_drafts_edits_and_returns_a_grade() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "hr1").await;
    let (one, v) = given(&e, &c, json!({ "from": "exam", "text": EXAM }), None).await;
    let id = v["id"].as_str().unwrap();
    let work = format!("{one}/work");
    let r = e.get_json(&c.teacher, &work).await;
    assert_eq!(
        (r["items"].clone(), r["missing"].clone(), r["chat"].clone()),
        (json!([]), json!([1, 2, 3]), json!(false))
    );

    // Number 1 hands in (the choice right, the year wrong); number 2 is still working.
    let pw = format!("{}/homework/{id}", c.pupil);
    let me = sign_in(&e, &c, 1).await;
    e.post_json(&me, &format!("{pw}/start"), None).await;
    let answers = json!({ "1": 0, "2": "1830", "3": "Samotny buntownik, kocha ojczyznę." });
    let (st, _, _) = e
        .call(
            "POST",
            &format!("{pw}/submit"),
            Some(&me),
            Some(json!({ "answers": answers })),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let two = sign_in(&e, &c, 2).await;
    e.post_json(&two, &format!("{pw}/start"), None).await;
    e.put_json(
        &two,
        &format!("{pw}/answers"),
        json!({ "answers": { "1": 1 } }),
    )
    .await;
    let r = e.get_json(&c.teacher, &work).await;
    let items = r["items"].as_array().unwrap();
    assert_eq!((items.len(), &r["missing"]), (2, &json!([3])));
    assert_eq!(
        (
            &items[0]["number"],
            &items[0]["auto_points"],
            &items[0]["max_points"]
        ),
        (&json!(1), &json!(1), &json!(6))
    );
    assert_eq!(items[0]["answers"], answers);
    assert_eq!(
        (&items[1]["number"], &items[1]["answers"]),
        (&json!(2), &json!({})),
        "work in progress is not shown"
    );
    let (sid, sid2) = (
        items[0]["id"].as_str().unwrap(),
        items[1]["id"].as_str().unwrap(),
    );
    let (st, v, _) = e
        .call(
            "POST",
            &format!("{work}/{sid2}/draft"),
            Some(&c.teacher),
            None,
        )
        .await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::CONFLICT, &json!("homework_not_submitted"))
    );

    // The draft (the mock model): the check's points kept, half of the open task's.
    let d = e
        .post_json(&c.teacher, &format!("{work}/{sid}/draft"), None)
        .await;
    assert_eq!(
        (&d["points"], &d["total"], &d["mark"]),
        (&json!({ "1": 1, "2": 0, "3": 2 }), &json!(3), &json!(null)),
        "{d}"
    );
    assert!(d["feedback"].as_str().is_some_and(|f| !f.is_empty()) && d["notes"]["3"].is_string());
    assert_eq!(
        e.get_json(&c.teacher, &work).await["items"][0]["draft"],
        d,
        "the draft is kept with the work"
    );
    let v = e.call("GET", &pw, Some(&me), None).await.1;
    assert_eq!(
        (v["state"].as_str(), v["returned"].is_null()),
        (Some("submitted"), true),
        "the pupil sees no draft"
    );

    // Out of range, or a task that is not there: refused.
    let grade = |points: serde_json::Value, notes: serde_json::Value, returned: bool| json!({ "feedback": "Znasz fakty; dopisz uzasadnienie.", "mark": "dobry (4)", "notes": notes, "points": points, "returned": returned });
    for bad in [
        grade(json!({ "3": 4 }), json!({}), true),
        grade(json!({}), json!({ "9": "x" }), true),
    ] {
        let (st, v, _) = e
            .call("PUT", &format!("{work}/{sid}"), Some(&c.teacher), Some(bad))
            .await;
        assert_eq!(
            (st, &v["error"]),
            (StatusCode::BAD_REQUEST, &json!("invalid_grade"))
        );
    }
    // Edited and returned: 1 + 0 (the check) + 3.
    let row = e
        .put_json(
            &c.teacher,
            &format!("{work}/{sid}"),
            grade(json!({ "3": 3 }), json!({ "3": "Dodaj przykład." }), true),
        )
        .await;
    assert_eq!(
        (&row["task_notes"]["total"], &row["mark"]),
        (&json!(4), &json!("dobry (4)")),
        "{row}"
    );
    assert!(row["returned_at"].is_string());
    let v = e.call("GET", &pw, Some(&me), None).await.1;
    let back = &v["returned"];
    assert_eq!(
        (
            v["state"].as_str(),
            &back["mark"],
            &back["total"],
            &back["max_points"]
        ),
        (Some("returned"), &json!("dobry (4)"), &json!(4), &json!(6)),
        "{v}"
    );
    assert_eq!(
        (&back["points"], &back["notes"]),
        (&json!({ "3": 3 }), &json!({ "3": "Dodaj przykład." }))
    );
    assert_eq!(
        e.call("GET", &format!("{}/homework", c.pupil), Some(&me), None)
            .await
            .1[0]["mark"],
        "dobry (4)"
    );
    assert_eq!(
        e.get_json(&c.teacher, &c.hw).await["items"][0]["returned"],
        1
    );

    // The CSV for the e-register: every number, a BOM and semicolons.
    let (st, ct, body) = e.bytes(&c.teacher, &format!("{one}/csv")).await;
    assert_eq!(
        (st, ct.as_str()),
        (StatusCode::OK, "text/csv; charset=utf-8")
    );
    let text = String::from_utf8(body).unwrap();
    assert_eq!(
        text,
        "\u{feff}Nr;Punkty;Maks.;Ocena;Stan\r\n1;4;6;dobry (4);zwrócona\r\n2;;6;;w trakcie\r\n3;;;;nie rozpoczęta\r\n"
    );

    // Taken back: the pupil sees the work as handed in again.
    let row = e
        .put_json(
            &c.teacher,
            &format!("{work}/{sid}"),
            grade(json!({ "3": 3 }), json!({}), false),
        )
        .await;
    assert!(row["returned_at"].is_null());
    assert_eq!(
        e.call("GET", &pw, Some(&me), None).await.1["state"],
        "submitted"
    );
    let mut tx = db::system_tx(&e.owner).await.unwrap();
    let events: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM audit_log WHERE action LIKE 'homework_return%' ORDER BY id",
    )
    .fetch_all(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(events, ["homework_returned", "homework_return_taken_back"]);

    // Only the class's teacher.
    let other = class(&e, "hr1b").await;
    assert_eq!(
        e.call("GET", &work, Some(&other.teacher), None).await.0,
        StatusCode::NOT_FOUND
    );
    let e = e.with_config(|c| c.homework = false);
    assert_eq!(
        e.call("GET", &work, Some(&c.teacher), None).await.0,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn test_the_draft_in_the_teachers_own_chat() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "hr2").await;
    let (one, v) = given(&e, &c, json!({ "from": "exam", "text": EXAM }), None).await;
    let pw = format!("{}/homework/{}", c.pupil, v["id"].as_str().unwrap());
    let me = sign_in(&e, &c, 1).await;
    e.post_json(&me, &format!("{pw}/start"), None).await;
    let answers =
        json!({ "1": 0, "2": "1822", "3": "Buntownik. Pisz do mnie: jan.kowalski@szkola.pl" });
    e.call(
        "POST",
        &format!("{pw}/submit"),
        Some(&me),
        Some(json!({ "answers": answers })),
    )
    .await;
    let (st, _, _) = e
        .call(
            "PUT",
            "/api/ai/own",
            Some(&c.teacher),
            Some(json!({ "provider": "chat", "model": "" })),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let work = format!("{one}/work");
    let r = e.get_json(&c.teacher, &work).await;
    assert_eq!(r["chat"], true);
    let sid = r["items"][0]["id"].as_str().unwrap();
    let (st, v, _) = e
        .call(
            "POST",
            &format!("{work}/{sid}/draft"),
            Some(&c.teacher),
            None,
        )
        .await;
    assert_eq!((st, &v["error"]), (StatusCode::CONFLICT, &json!("ai_chat")));

    // The prompt: the task, the key, the answer fenced and scrubbed; no number.
    let p = e
        .get_json(&c.teacher, &format!("{work}/{sid}/prompt"))
        .await;
    let text = p["text"].as_str().unwrap();
    assert!(
        text.contains("Klucz: 1822")
            && text.contains("Odpowiedź ucznia: <<<Buntownik. Pisz do mnie: [usunięto]>>>"),
        "{text}"
    );
    assert!(!text.contains("kowalski") && !text.contains("Nr 1") && !text.contains("numer 1"));

    // The chat's answer, with text around it: fitted like a model's (9 points of 3 -> 3).
    let answer = "Oto szkic:\n```json\n{\"feedback\": \"Dobrze.\", \"tasks\": [{\"n\": 3, \"points\": 9, \"note\": \"Rozwiń.\"}]}\n```";
    let d = e
        .post_json(
            &c.teacher,
            &format!("{work}/{sid}/paste"),
            Some(json!({ "text": answer })),
        )
        .await;
    assert_eq!(
        (&d["points"], &d["total"], &d["feedback"]),
        (
            &json!({ "1": 1, "2": 2, "3": 3 }),
            &json!(6),
            &json!("Dobrze.")
        ),
        "{d}"
    );
    for (text, code) in [
        ("bez odpowiedzi", "paste_not_json"),
        ("{\"tasks\": []}", "paste_no_grade"),
    ] {
        let (st, v, _) = e
            .call(
                "POST",
                &format!("{work}/{sid}/paste"),
                Some(&c.teacher),
                Some(json!({ "text": text })),
            )
            .await;
        assert_eq!(
            (st, &v["error"]),
            (StatusCode::BAD_REQUEST, &json!(code)),
            "{text}"
        );
    }
}

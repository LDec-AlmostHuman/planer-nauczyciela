//! Phase 23 Stage 3, step A4: a pupil's report - what Planer recorded, added up for the class's own
//! teacher - the summary "jak się uczy" (a model, or the teacher's own chat) and its suggestions,
//! which change the profile only when the teacher accepts them.

mod common;

use axum::http::StatusCode;
use common::homework::{Class, EXAM, class, given, sign_in};
use common::{Env, d, env};
use serde_json::{Value, json};

fn url(c: &Class, number: u8) -> String {
    format!("/api/classes/{}/profiles/{number}/report", c.id)
}

/// Pupil 1: two days in the shared lesson, the question right at the second try.
async fn studied(e: &Env, c: &Class) -> String {
    e.post_json(
        &c.teacher,
        &format!("/api/studio/designs/{}/share", c.design),
        None,
    )
    .await;
    let activity = format!("{}/lessons/{}/activity", c.pupil, c.design);
    let me = sign_in(e, c, 1).await;
    for body in [
        json!({ "part": "worksheet", "opened": true }),
        json!({ "part": "worksheet", "seconds": 120 }),
        json!({ "part": "worksheet", "seconds": 120 }),
        json!({ "part": "note", "opened": true }),
        json!({ "part": "note", "seconds": 20 }),
        json!({ "answered": false }),
        json!({ "answered": true }),
        json!({ "ticked": [2, 3] }),
    ] {
        let st = e.call("POST", &activity, Some(&me), Some(body)).await.0;
        assert_eq!(st, StatusCode::NO_CONTENT);
    }
    e.set_today(d(2026, 10, 2));
    let again = json!({ "part": "worksheet", "opened": true, "seconds": 60 });
    let st = e.call("POST", &activity, Some(&me), Some(again)).await.0;
    assert_eq!(st, StatusCode::NO_CONTENT);
    me
}

/// A test given to the class; pupil 1 hands it in (3 points of 6 checked automatically, the open
/// task waits for the teacher). Returns the teacher's address of its works.
async fn handed_in(e: &Env, c: &Class, me: &str) -> String {
    let (one, v) = given(e, c, json!({ "from": "exam", "text": EXAM }), None).await;
    let pw = format!("{}/homework/{}", c.pupil, v["id"].as_str().unwrap());
    e.post_json(me, &format!("{pw}/start"), None).await;
    let answers = json!({ "answers": { "1": 0, "2": "1822", "3": "Buntownik." } });
    e.call("POST", &format!("{pw}/submit"), Some(me), Some(answers))
        .await;
    format!("{one}/work")
}

/// The teacher gives 2 points for the open task: 5 of 6.
async fn grade(e: &Env, c: &Class, work: &str) {
    let sid = e.get_json(&c.teacher, work).await["items"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let body = json!({ "feedback": "", "mark": "", "points": { "3": 2 }, "returned": false });
    e.put_json(&c.teacher, &format!("{work}/{sid}"), body).await;
}

async fn refused(e: &Env, who: &str, method: &str, url: &str, body: Option<Value>) -> (u16, Value) {
    let (st, v, _) = e.call(method, url, Some(who), body).await;
    (st.as_u16(), v["error"].clone())
}

#[tokio::test]
async fn test_the_report_adds_up_lessons_and_works() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "pr1").await;
    let empty = e.get_json(&c.teacher, &url(&c, 1)).await;
    assert_eq!(
        (
            &empty["lessons"],
            &empty["works"],
            &empty["enough"],
            &empty["summary"]
        ),
        (&json!([]), &json!([]), &json!(false), &json!(null))
    );
    assert_eq!(
        refused(
            &e,
            &c.teacher,
            "POST",
            &format!("{}/draft", url(&c, 1)),
            None
        )
        .await,
        (409, json!("report_no_data"))
    );

    let me = studied(&e, &c).await;
    let work = handed_in(&e, &c, &me).await;

    let r = e.get_json(&c.teacher, &url(&c, 1)).await;
    let l = &r["lessons"][0];
    assert_eq!(r["lessons"].as_array().unwrap().len(), 1);
    assert_eq!(
        (
            &l["days"],
            &l["first_day"],
            &l["day"],
            &l["shared"],
            &l["own"]
        ),
        (
            &json!(2),
            &json!("2026-10-01"),
            &json!("2026-10-02"),
            &json!(true),
            &json!(false)
        ),
        "{l}"
    );
    assert!(l["topic"].as_str().is_some_and(|t| !t.is_empty()));
    assert_eq!(
        l["parts"],
        json!([
            { "part": "worksheet", "seconds": 300, "opens": 2 },
            { "part": "note", "seconds": 20, "opens": 1 },
        ]),
        "a part once, both days together"
    );
    assert_eq!(
        l["check"],
        json!({ "tries": 2, "first_right": false, "right": true, "ticked": 2, "items": 3 })
    );
    assert_eq!(
        r["time"],
        json!([{ "day": "2026-10-01", "seconds": 260 }, { "day": "2026-10-02", "seconds": 60 }])
    );
    let w = &r["works"][0];
    assert_eq!(
        (&w["state"], &w["points"], &w["max"], &w["mark"]),
        (&json!("submitted"), &json!(3), &json!(6), &json!(null)),
        "the automatic check's points until the teacher grades: {w}"
    );
    assert_eq!((&w["graded"], &r["enough"]), (&json!(false), &json!(true)));
    grade(&e, &c, &work).await;
    let r = e.get_json(&c.teacher, &url(&c, 1)).await;
    let w = &r["works"][0];
    assert_eq!(
        (&w["graded"], &w["points"]),
        (&json!(true), &json!(5)),
        "{w}"
    );

    // Another number has its own, and nobody else sees either.
    let two = e.get_json(&c.teacher, &url(&c, 2)).await;
    assert_eq!(
        (&two["lessons"], &two["works"][0]["state"]),
        (&json!([]), &json!("todo"))
    );
    assert_eq!(
        refused(&e, &c.teacher, "GET", &url(&c, 9), None).await.0,
        404
    );
    let (other, _) = e.polish_class("pr1x").await;
    assert!(refused(&e, &other, "GET", &url(&c, 1), None).await.0 >= 403);
    assert_eq!(
        refused(&e, &me, "GET", &url(&c, 1), None).await.0,
        401,
        "nor the pupil"
    );
}

#[tokio::test]
async fn test_a_suggestion_changes_the_profile_only_when_accepted() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "pr2").await;
    let me = studied(&e, &c).await;
    let profile = format!("/api/classes/{}/profiles/1", c.id);
    e.put_json(
        &c.teacher,
        &profile,
        json!({ "needs": ["shorter_texts"], "note": "lubi sport" }),
    )
    .await;
    let draft = format!("{}/draft", url(&c, 1));
    let r = e.post_json(&c.teacher, &draft, None).await;
    assert_eq!(
        r["summary"]["suggestions"],
        json!([]),
        "one lesson is not enough to change a profile"
    );
    let work = handed_in(&e, &c, &me).await;
    grade(&e, &c, &work).await;
    let answer = format!("{}/suggestions", url(&c, 1));
    let r = e.post_json(&c.teacher, &draft, None).await;
    let s = &r["summary"];
    assert!(
        s["summary"].as_str().unwrap().contains("Karta pracy"),
        "{s}"
    );
    assert_eq!(
        (
            &s["suggestions"][0]["need"],
            &s["suggestions"][0]["change"],
            &s["suggestions"][0]["state"]
        ),
        (&json!("step_by_step"), &json!("add"), &json!("open"))
    );
    assert_eq!(r["needs"], json!(["shorter_texts"]), "nothing changed yet");

    let yes = json!({ "need": "step_by_step", "accept": true });
    let r = e.post_json(&c.teacher, &answer, Some(yes.clone())).await;
    assert_eq!(
        (
            &r["needs"],
            &r["note"],
            &r["summary"]["suggestions"][0]["state"]
        ),
        (
            &json!(["shorter_texts", "step_by_step"]),
            &json!("lubi sport"),
            &json!("accepted")
        )
    );
    assert_eq!(
        refused(&e, &c.teacher, "POST", &answer, Some(yes)).await,
        (409, json!("suggestion_answered"))
    );
    // A new summary looks at the new profile; "Odrzuć" leaves it.
    let r = e.post_json(&c.teacher, &draft, None).await;
    assert_eq!(r["summary"]["suggestions"][0]["need"], "visual_support");
    let no = json!({ "need": "visual_support", "accept": false });
    let r = e.post_json(&c.teacher, &answer, Some(no)).await;
    assert_eq!(
        (&r["needs"], &r["summary"]["suggestions"][0]["state"]),
        (
            &json!(["shorter_texts", "step_by_step"]),
            &json!("dismissed")
        )
    );
    // It is there the next time, and goes with the number.
    let r = e.get_json(&c.teacher, &url(&c, 1)).await;
    assert_eq!(r["summary"]["suggestions"][0]["state"], "dismissed");
    let one = format!("/api/classes/{}/seats/1", c.id);
    e.call("DELETE", &one, Some(&c.teacher), None).await;
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM pupil_reports")
        .fetch_one(&e.owner)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

#[tokio::test]
async fn test_the_summary_in_the_teachers_own_chat() {
    let e = env(d(2026, 10, 1)).await;
    let c = class(&e, "pr3").await;
    let me = studied(&e, &c).await;
    let work = handed_in(&e, &c, &me).await;
    grade(&e, &c, &work).await;
    let note =
        json!({ "needs": ["plain_language"], "note": "pisać do mamy: anna.nowak@poczta.pl" });
    e.put_json(
        &c.teacher,
        &format!("/api/classes/{}/profiles/1", c.id),
        note,
    )
    .await;
    e.put_json(
        &c.teacher,
        "/api/ai/own",
        json!({ "provider": "chat", "model": "" }),
    )
    .await;
    let one = url(&c, 1);
    assert_eq!(e.get_json(&c.teacher, &one).await["chat"], true);
    assert_eq!(
        refused(&e, &c.teacher, "POST", &format!("{one}/draft"), None).await,
        (409, json!("ai_chat"))
    );
    let p = e.get_json(&c.teacher, &format!("{one}/prompt")).await;
    let text = p["text"].as_str().unwrap();
    for s in [
        "Karta pracy: 5 min, otwarcia: 2",
        "pierwsza odpowiedź zła, prób 2, na koniec dobra odpowiedź",
        "zaznaczone 2 z 3",
        "prosty język",
    ] {
        assert!(text.contains(s), "{s}\n{text}");
    }
    assert!(
        !text.contains("anna.nowak") && !text.to_lowercase().contains("numer 1"),
        "{text}"
    );

    let paste = format!("{one}/paste");
    let good = "Proszę:\n```json\n{\"summary\": \"Uczeń najdłużej pracuje z kartą pracy (5 min). Na pytanie odpowiada \
dobrze przy drugiej próbie.\", \"suggestions\": [{\"need\": \"plain_language\", \"change\": \"remove\", \"reason\": \
\"Czyta notatkę krótko.\"}, {\"need\": \"plain_language\", \"change\": \"add\", \"reason\": \"x\"}]}\n```";
    let r = e
        .post_json(&c.teacher, &paste, Some(json!({ "text": good })))
        .await;
    assert_eq!(
        r["summary"]["suggestions"].as_array().unwrap().len(),
        1,
        "{r}"
    );
    for (text, code) in [
        ("bez odpowiedzi", "paste_not_json"),
        (
            "{\"summary\": \"Uczeń ma 88 punktów. To dużo.\", \"suggestions\": []}",
            "paste_no_report",
        ),
    ] {
        assert_eq!(
            refused(
                &e,
                &c.teacher,
                "POST",
                &paste,
                Some(json!({ "text": text }))
            )
            .await,
            (400, json!(code)),
            "{text}"
        );
    }
}

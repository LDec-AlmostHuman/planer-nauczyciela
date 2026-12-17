//! Phase 23 Stage 1: the class code (made, renewed, switched off, expiring), "Sala lekcyjna",
//! its QR code, and what guards the pupils' pages - the flag, the licence, the limit of wrong
//! codes - and that a pupils' visit leaves nothing behind but a count.

mod common;

use axum::http::StatusCode;
use chrono::{Duration, Utc};
use common::{Env, d, env};
use serde_json::json;

/// A class with a shared final lesson and a code; returns (teacher, card URL, code, lesson URL).
async fn shared_class(e: &Env, prefix: &str) -> (String, String, String, String) {
    let (t, class_id) = e.polish_class(prefix).await;
    let url = e.final_design(&t, &class_id).await;
    e.post_json(&t, &format!("{url}/share"), None).await;
    let card = format!("/api/classes/{class_id}/pupils");
    let code = e.post_json(&t, &format!("{card}/code"), None).await["code"]["code"]
        .as_str()
        .unwrap()
        .to_string();
    let lesson = format!(
        "/api/public/class/{code}/lessons/{}",
        url.rsplit('/').next().unwrap()
    );
    (t, card, code, lesson)
}

async fn status(e: &Env, uri: &str) -> StatusCode {
    e.call("GET", uri, None, None).await.0
}

#[tokio::test]
async fn test_the_code_is_renewed_switched_off_and_expires() {
    let e = env(d(2026, 10, 1)).await;
    let (t, card, code, _) = shared_class(&e, "pc1").await;
    let page = |c: &str| format!("/api/public/class/{c}");
    assert_eq!(status(&e, &page(&code)).await, StatusCode::OK);

    // "Sala lekcyjna": an https link only.
    let set = |active: bool, exp: Option<String>, url: &str| json!({ "active": active, "expires_at": exp, "meeting_url": url });
    let (st, v, _) = e
        .call(
            "PUT",
            &format!("{card}/code"),
            Some(&t),
            Some(set(true, None, "http://meet.google.com/x")),
        )
        .await;
    assert_eq!(
        (st, v["error"].clone()),
        (StatusCode::BAD_REQUEST, json!("invalid_meeting_url"))
    );
    let meet = "https://meet.google.com/abc-defg-hij";
    let v = e
        .put_json(&t, &format!("{card}/code"), set(true, None, meet))
        .await;
    assert_eq!(v["code"]["meeting_url"], meet, "{v}");
    assert_eq!(
        e.call("GET", &page(&code), None, None).await.1["meeting_url"],
        meet
    );

    // Switched off: pupils cannot come in; on again: they can.
    let v = e
        .put_json(&t, &format!("{card}/code"), set(false, None, meet))
        .await;
    assert_eq!(
        (v["code"]["active"].clone(), v["code"]["open"].clone()),
        (json!(false), json!(false))
    );
    assert_eq!(status(&e, &page(&code)).await, StatusCode::NOT_FOUND);
    e.put_json(&t, &format!("{card}/code"), set(true, None, meet))
        .await;
    assert_eq!(status(&e, &page(&code)).await, StatusCode::OK);

    // An expiry in the past or more than 400 days ahead is refused; a valid one ends access.
    for bad in [
        Utc::now() - Duration::hours(1),
        Utc::now() + Duration::days(401),
    ] {
        let (st, v, _) = e
            .call(
                "PUT",
                &format!("{card}/code"),
                Some(&t),
                Some(set(true, Some(bad.to_rfc3339()), meet)),
            )
            .await;
        assert_eq!(
            (st, v["error"].clone()),
            (StatusCode::BAD_REQUEST, json!("invalid_expiry"))
        );
    }
    let soon = (Utc::now() + Duration::days(7)).to_rfc3339();
    let v = e
        .put_json(&t, &format!("{card}/code"), set(true, Some(soon), meet))
        .await;
    assert!(v["code"]["expires_at"].is_string(), "{v}");
    sqlx::query("UPDATE class_codes SET expires_at = now() - interval '1 minute'")
        .execute(&e.owner)
        .await
        .unwrap();
    assert_eq!(status(&e, &page(&code)).await, StatusCode::NOT_FOUND);
    assert_eq!(e.get_json(&t, &card).await["code"]["open"], false);

    // Renewed: a new code, the old one stops at once; the link kept, the passed expiry dropped.
    let v = e.post_json(&t, &format!("{card}/code"), None).await;
    let new = v["code"]["code"].as_str().unwrap().to_string();
    assert_ne!(new, code);
    assert_eq!(v["code"]["meeting_url"], meet, "{v}");
    assert!(v["code"]["expires_at"].is_null(), "{v}");
    assert_eq!(status(&e, &page(&code)).await, StatusCode::NOT_FOUND);
    assert_eq!(status(&e, &page(&new)).await, StatusCode::OK);

    // The QR code: only a link to this class's code is drawn.
    let qr = |link: &str| format!("{card}/qr.svg?link={}", urlencode(link));
    let (st, ct, svg) = e
        .bytes(&t, &qr(&format!("http://192.168.1.20:5190/klasa/{new}")))
        .await;
    assert_eq!((st, ct.as_str()), (StatusCode::OK, "image/svg+xml"));
    assert!(String::from_utf8(svg).unwrap().contains("<svg"));
    for bad in [
        format!("https://x.pl/klasa/{code}"),
        format!("javascript:x/klasa/{new}"),
    ] {
        assert_eq!(
            e.call("GET", &qr(&bad), Some(&t), None).await.0,
            StatusCode::BAD_REQUEST
        );
    }
}

fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Rows of every table (the owner sees past row-level security).
async fn rows(e: &Env) -> Vec<(String, i64)> {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT tablename::text FROM pg_tables WHERE schemaname = 'public' ORDER BY tablename",
    )
    .fetch_all(&e.owner)
    .await
    .unwrap();
    let mut out = Vec::new();
    for t in tables {
        let n: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM \"{t}\""))
            .fetch_one(&e.owner)
            .await
            .unwrap();
        out.push((t, n));
    }
    out
}

#[tokio::test]
async fn test_a_pupils_visit_leaves_only_a_count() {
    let e = env(d(2026, 10, 1)).await;
    let (_, _, code, lesson) = shared_class(&e, "pc2").await;
    let before = rows(&e).await;
    for _ in 0..3 {
        assert_eq!(
            status(&e, &format!("/api/public/class/{code}")).await,
            StatusCode::OK
        );
        assert_eq!(status(&e, &lesson).await, StatusCode::OK);
    }
    assert_eq!(
        status(&e, "/api/public/class/ZZZZ-ZZZZ").await,
        StatusCode::NOT_FOUND
    );
    // No new row anywhere (no visit, no IP, no audit entry); only the count went up.
    assert_eq!(rows(&e).await, before);
    let opens: i32 = sqlx::query_scalar("SELECT opens FROM shared_lessons")
        .fetch_one(&e.owner)
        .await
        .unwrap();
    assert_eq!(opens, 3);
}

#[tokio::test]
async fn test_guessing_codes_is_refused_even_for_a_right_one() {
    let e = env(d(2026, 10, 1)).await;
    let (_, _, code, _) = shared_class(&e, "pc3").await;
    // Typos that cannot be a code count too.
    for i in 0..60 {
        let wrong = if i % 2 == 0 { "ZZZZ-ZZZZ" } else { "nie-kod" };
        assert_eq!(
            status(&e, &format!("/api/public/class/{wrong}")).await,
            StatusCode::NOT_FOUND
        );
    }
    // Out of wrong codes: every code is refused for a while, the right one too.
    for c in ["ZZZZ-ZZZZ", code.as_str()] {
        assert_eq!(
            status(&e, &format!("/api/public/class/{c}")).await,
            StatusCode::TOO_MANY_REQUESTS
        );
    }
}

#[tokio::test]
async fn test_the_pupils_pages_need_the_flag_and_a_licence() {
    let e = env(d(2026, 10, 1)).await;
    let (t, card, code, lesson) = shared_class(&e, "pc4").await;
    let page = format!("/api/public/class/{code}");
    // The school's licence ends (25 June 2027): the class page closes with it.
    *e.today.lock().unwrap() = d(2027, 7, 1);
    assert_eq!(status(&e, &page).await, StatusCode::NOT_FOUND);
    *e.today.lock().unwrap() = d(2026, 10, 1);
    assert_eq!(status(&e, &page).await, StatusCode::OK);
    // The module off (the deploy's default): every route of it is "not found".
    let e = e.with_config(|c| c.pupil_module = false);
    assert_eq!(status(&e, &page).await, StatusCode::NOT_FOUND);
    assert_eq!(status(&e, &lesson).await, StatusCode::NOT_FOUND);
    for (m, uri) in [("GET", card.clone()), ("POST", format!("{card}/code"))] {
        assert_eq!(
            e.call(m, &uri, Some(&t), None).await.0,
            StatusCode::NOT_FOUND,
            "{uri}"
        );
    }
    let (_, v, _) = e.call("GET", "/api/meta/features", None, None).await;
    assert_eq!(v["pupil_module"], false);
}

#[tokio::test]
async fn test_the_kits_pupils_port_serves_only_the_pupils_pages() {
    use axum::body::Body;
    use axum::http::{Request, header};
    use tower::ServiceExt;

    // The app's files, so a path the port does not serve could fall back to index.html.
    let dir = std::env::temp_dir().join(format!("pupils-port-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("index.html"),
        "<!doctype html><title>Planer</title>",
    )
    .unwrap();
    let static_dir = dir.to_string_lossy().to_string();
    let e = env(d(2026, 10, 1))
        .await
        .with_config(|c| c.static_dir = static_dir);
    let (t, _, code, lesson) = shared_class(&e, "pc5").await;
    let pupils = api::pupil_router(e.state.clone());
    let call = |method: &str, uri: &str, cookie: Option<&str>| {
        let mut b = Request::builder().method(method).uri(uri);
        if let Some(c) = cookie {
            b = b.header(header::COOKIE, c);
        }
        let body = if method == "POST" {
            b = b.header(header::CONTENT_TYPE, "application/json");
            Body::from(r#"{"email":"ewa@pc5.pl","password":"user-password-1"}"#)
        } else {
            Body::empty()
        };
        pupils.clone().oneshot(b.body(body).unwrap())
    };
    for uri in [format!("/api/public/class/{code}"), lesson] {
        assert_eq!(
            call("GET", &uri, None).await.unwrap().status(),
            StatusCode::OK,
            "{uri}"
        );
    }
    // Nothing of the teacher's - not even with the teacher's own session.
    for (m, uri) in [
        ("POST", "/api/auth/login"),
        ("GET", "/api/auth/me"),
        ("GET", "/api/classes"),
        ("GET", "/api/meta/features"),
    ] {
        let res = call(m, uri, Some(&t)).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND, "{m} {uri}");
    }
    // The pupils' pages themselves are the app's (its own routing).
    let res = call("GET", &format!("/klasa/{code}"), None).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    std::fs::remove_dir_all(&dir).ok();
}

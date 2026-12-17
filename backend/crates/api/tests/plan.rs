//! Phase 10 year plan: reserve, lesson status, postponing a lesson (lost slot + reflow), repeat
//! lessons, restoring a slot, and the guards that keep lessons that took place where they were.

mod common;

use common::plan::{id, lessons};
use common::{d, env};
use serde_json::{Value, json};

#[tokio::test]
async fn test_reserve_postpone_repeat_restore() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("p1").await;
    let err = e
        .post_json(
            &t,
            &format!("/api/classes/{class_id}/programme"),
            Some(json!({ "prompt": "x", "reserve": 1000 })),
        )
        .await;
    assert_eq!(err["error"], "invalid_reserve");

    let p = e
        .post_json(
            &t,
            &format!("/api/classes/{class_id}/programme"),
            Some(json!({ "prompt": "Plan", "reserve": 4 })),
        )
        .await;
    let pid = p["id"].as_str().unwrap().to_string();
    e.drain().await;
    let p = e
        .get_json(&t, &format!("/api/classes/{class_id}/programme"))
        .await;
    let total = p["total_slots"].as_u64().unwrap();
    let sum = |p: &Value| {
        p["outline"]["units"]
            .as_array()
            .unwrap()
            .iter()
            .map(|u| u["lessons"].as_u64().unwrap())
            .sum::<u64>()
    };
    assert_eq!((sum(&p), p["reserve"].clone()), (total - 4, json!(4)));
    assert_eq!(
        p["reserve_max"].as_u64(),
        Some(total / 4),
        "a plan from a prompt keeps at most a quarter free"
    );
    let p = e
        .put_json(
            &t,
            &format!("/api/programmes/{pid}/reserve"),
            json!({ "reserve": 6 }),
        )
        .await;
    assert_eq!(sum(&p), total - 6, "{p}");
    e.post_json(&t, &format!("/api/programmes/{pid}/approve"), None)
        .await;
    e.drain().await;

    let s = e.plan(&t, &pid).await;
    assert_eq!(
        (s["plan"]["slots"].as_u64(), s["plan"]["free"].clone()),
        (Some(total), json!(6))
    );
    let ls = lessons(&s);
    assert!(
        ls[0]["requirements"]
            .as_array()
            .is_some_and(|r| !r.is_empty()),
        "mock lessons carry requirement tags"
    );

    let st = |status: &str| json!({ "status": status, "note": "uwaga" });
    let l = e
        .put_json(
            &t,
            &format!("/api/lessons/{}/status", id(&ls[2])),
            st("done"),
        )
        .await;
    assert_eq!(
        (l["status"].clone(), l["status_note"].clone()),
        (json!("done"), json!("uwaga"))
    );
    assert_eq!(
        e.post_json(&t, &format!("/api/lessons/{}/postpone", id(&ls[1])), None)
            .await["error"],
        "done_after"
    );
    assert_eq!(
        e.post_json(&t, &format!("/api/lessons/{}/postpone", id(&ls[2])), None)
            .await["error"],
        "lesson_done"
    );
    assert_eq!(
        e.put_json(
            &t,
            &format!("/api/lessons/{}/status", id(&ls[2])),
            st("maybe")
        )
        .await["error"],
        "invalid_lesson"
    );

    let s = e
        .post_json(
            &t,
            &format!("/api/lessons/{}/postpone", id(&ls[5])),
            Some(json!({ "reason": "wycieczka" })),
        )
        .await;
    let after = lessons(&s);
    assert_eq!(
        (
            s["plan"]["free"].clone(),
            s["plan"]["lost"][0]["reason"].clone()
        ),
        (json!(5), json!("wycieczka"))
    );
    assert_eq!(after[4]["date"], ls[4]["date"]);
    assert_eq!(
        after[5]["date"], ls[6]["date"],
        "postponed lesson takes the next slot"
    );

    let s = e
        .post_json(&t, &format!("/api/lessons/{}/repeat", id(&after[3])), None)
        .await;
    let rep = lessons(&s);
    assert_eq!(
        (rep.len(), s["plan"]["free"].clone()),
        (after.len() + 1, json!(4))
    );
    assert_eq!(
        (rep[4]["added"].clone(), rep[4]["unit_index"].clone()),
        (json!(true), after[3]["unit_index"].clone())
    );
    assert!(rep[4]["topic"].as_str().unwrap().starts_with("Powtórka: "));
    let p = e
        .get_json(&t, &format!("/api/classes/{class_id}/programme"))
        .await;
    assert_eq!(
        sum(&p),
        total - 6 + 1,
        "unit ranges follow the inserted lesson"
    );

    let (st_code, err, _) = e
        .call(
            "DELETE",
            &format!("/api/lessons/{}", id(&rep[3])),
            Some(&t),
            None,
        )
        .await;
    assert_eq!(
        (st_code.as_u16(), err["error"].clone()),
        (400, json!("not_removable"))
    );
    let s = e
        .call(
            "DELETE",
            &format!("/api/lessons/{}", id(&rep[4])),
            Some(&t),
            None,
        )
        .await
        .1;
    assert_eq!(
        (lessons(&s).len(), s["plan"]["free"].clone()),
        (after.len(), json!(5))
    );

    let lost = &s["plan"]["lost"][0];
    let url = format!(
        "/api/programmes/{pid}/lost/{}/{}",
        lost["date"].as_str().unwrap(),
        lost["n"]
    );
    let s = e.call("DELETE", &url, Some(&t), None).await.1;
    assert_eq!(s["plan"]["free"], 6);
    assert_eq!(lessons(&s)[5]["date"], ls[5]["date"], "slot given back");

    let last = id(lessons(&s).last().unwrap());
    let mut moved = 0;
    loop {
        let r = e
            .post_json(&t, &format!("/api/lessons/{last}/postpone"), None)
            .await;
        if r.get("error").is_some() {
            assert_eq!(r["error"], "no_reserve");
            break;
        }
        moved += 1;
    }
    assert_eq!(moved, 6);
}

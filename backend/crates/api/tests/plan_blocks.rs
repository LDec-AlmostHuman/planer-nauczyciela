//! Phase 22 (C3, the pilot teacher's rozkład "Temat · 2 godz."): topics of several hours. A topic of N hours
//! is N lessons; the teacher joins a lesson to the topic before or splits it off, a topic is
//! renamed for all its hours, a repeat goes after the whole topic, and an imported rozkład's
//! hours column makes the topics.

mod common;

use common::plan::{id, lessons};
use common::{d, env};
use serde_json::{Value, json};

fn conts(ls: &[Value]) -> Vec<bool> {
    ls.iter().map(|l| l["cont"].as_bool().unwrap()).collect()
}

#[tokio::test]
async fn test_join_split_rename_and_repeat_after_the_topic() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("bl1").await;
    let pid = e.ready_programme(&t, &class_id, 3).await;
    let ls = lessons(&e.plan(&t, &pid).await);
    assert!(
        ls[..7]
            .iter()
            .all(|l| l["unit_index"] == ls[0]["unit_index"])
    );
    assert!(
        conts(&ls).iter().all(|c| !c),
        "the mock gives one hour per topic"
    );
    let cont = |i: usize| format!("/api/lessons/{}/cont", id(&ls[i]));
    let on = json!({ "cont": true });

    // Lesson 2 continues lesson 1: it takes its topic.
    let s = e.put_json(&t, &cont(1), on.clone()).await;
    let now = lessons(&s);
    assert_eq!(conts(&now)[..3], [false, true, false], "{s}");
    assert_eq!(now[1]["topic"], ls[0]["topic"]);
    assert_eq!(now[1]["date"], ls[1]["date"], "dates do not move");
    // The first lesson of a unit starts a topic.
    let err = e.put_json(&t, &cont(0), on.clone()).await;
    assert_eq!(err["error"], "block_unit_start");
    // Renaming one hour renames the topic.
    let mut edit = now[1].clone();
    edit["topic"] = json!("Reklama w mediach społecznościowych");
    let saved = e
        .put_json(&t, &format!("/api/lessons/{}", id(&ls[1])), edit)
        .await;
    assert_eq!(
        saved["topic"], "Reklama w mediach społecznościowych",
        "{saved}"
    );
    let now = lessons(&e.plan(&t, &pid).await);
    assert_eq!(now[0]["topic"], "Reklama w mediach społecznościowych");
    // Four hours at most: 1-4 is one topic, lesson 5 cannot join it.
    for i in [2, 3] {
        e.put_json(&t, &cont(i), on.clone()).await;
    }
    let err = e.put_json(&t, &cont(4), on.clone()).await;
    assert_eq!(err["error"], "block_too_long");
    // The studio prepares one pack for the topic: from any hour, linked to the first, 4 × 45 min.
    let v = e
        .post_json(&t, &format!("/api/studio/from-lesson/{}", id(&ls[2])), None)
        .await;
    assert_eq!(v["lesson_id"], ls[0]["id"], "{v}");
    assert_eq!(v["duration"], 180);
    assert_eq!(v["topic"], "Reklama w mediach społecznościowych");
    assert!(
        v["notes"]
            .as_str()
            .unwrap()
            .contains("na 4 godz. lekcyjne (lekcje 1-4)")
    );
    let again = e
        .post_json(&t, &format!("/api/studio/from-lesson/{}", id(&ls[3])), None)
        .await;
    assert_eq!(again["id"], v["id"], "the same pack from another hour");

    // A repeat of lesson 1 goes after the whole topic (lessons 1-4).
    let s = e
        .post_json(&t, &format!("/api/lessons/{}/repeat", id(&ls[0])), None)
        .await;
    let now = lessons(&s);
    assert_eq!(
        (now[4]["added"].as_bool(), now[4]["cont"].as_bool()),
        (Some(true), Some(false)),
        "{s}"
    );
    assert_eq!(conts(&now)[..6], [false, true, true, true, false, false]);
    // Splitting lesson 3 off: lesson 4 stays with it.
    let s = e.put_json(&t, &cont(2), json!({ "cont": false })).await;
    assert_eq!(conts(&lessons(&s))[..4], [false, true, false, true]);
    // The lesson after the repeat continues it; removing the repeat makes it a topic again.
    let repeat = id(&now[4]);
    let s = e
        .put_json(&t, &format!("/api/lessons/{}/cont", id(&now[5])), on)
        .await;
    assert_eq!(lessons(&s)[5]["cont"], true);
    let (_, s, _) = e
        .call("DELETE", &format!("/api/lessons/{repeat}"), Some(&t), None)
        .await;
    let now = lessons(&s);
    assert_eq!(now[4]["id"], ls[4]["id"]);
    assert_eq!(now[4]["cont"], false, "{s}");
}

#[tokio::test]
async fn test_an_imported_hours_column_makes_the_topics() {
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("bl2").await;
    let parsed = e
        .post_json(
            &t,
            "/api/rozklad/parse",
            Some(json!({ "text": "1.\nCzym są dane?\n2 godz.\n2.\nDane pierwotne\n3. Projekt (6 godz.)\n4. Sprawdzian\n" })),
        )
        .await;
    let hours: Vec<u64> = parsed["topics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["hours"].as_u64().unwrap())
        .collect();
    assert_eq!(hours, [2, 1, 6, 1], "{parsed}");
    let topics: Vec<Value> = parsed["topics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| json!({ "topic": x["topic"], "hours": x["hours"] }))
        .collect();
    let url = format!("/api/classes/{class_id}/programme/import");
    let p = e
        .post_json(
            &t,
            &url,
            Some(json!({ "topics": topics, "source": "rozkład.docx" })),
        )
        .await;
    let pid = p["id"].as_str().unwrap().to_string();
    let ls = lessons(&e.plan(&t, &pid).await);
    assert_eq!(ls.len(), 10, "{p}");
    // A six-hour project is a topic of four hours and one of two (the most a topic may have).
    let want = [
        false, true, false, false, true, true, true, false, true, false,
    ];
    assert_eq!(conts(&ls), want);
    assert_eq!(ls[8]["topic"], "Projekt");
    // The AI fill keeps the topics and their hours.
    e.post_json(&t, &format!("/api/programmes/{pid}/fill"), None)
        .await;
    e.drain().await;
    let after = lessons(&e.plan(&t, &pid).await);
    assert_eq!(conts(&after), want);
    assert_eq!(after[1]["topic"], "Czym są dane?");
    assert!(
        after[1]["objectives"]
            .as_array()
            .is_some_and(|o| !o.is_empty())
    );
    // Plain topic strings work too - "Temat (2 godz.)" as the check list and the simple rozkład
    // print it; hours must be 1-40.
    let bad = json!({ "topics": [{ "topic": "A", "hours": 41 }], "replace": true });
    assert_eq!(
        e.post_json(&t, &url, Some(bad)).await["error"],
        "invalid_rozklad"
    );
    let plain = json!({ "topics": ["A", "B (2 godz.)"], "replace": true });
    let p = e.post_json(&t, &url, Some(plain)).await;
    let ls = lessons(&e.plan(&t, p["id"].as_str().unwrap()).await);
    assert_eq!(conts(&ls), [false, false, true], "{p}");
    assert_eq!(ls[2]["topic"], "B");
}

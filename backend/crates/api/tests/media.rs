//! Phase 12 multimedia (CR-03): optional animation material, its export and scenes as items;
//! film metadata on links and the availability check; flag off refuses animation.

mod common;

use common::{d, env};
use serde_json::json;
use std::sync::Arc;

#[tokio::test]
async fn test_animation_material_and_video_checks() {
    let mut e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("m1").await;
    let film = json!({ "kind": "link", "title": "Film o balladzie", "url": "https://example.org/film",
        "video": { "duration_seconds": 300, "start": 60, "end": 150, "checked_on": "2026-01-10" } });
    let src = e.post_json(&t, "/api/studio/sources", Some(film)).await;
    assert_eq!(src["video"]["end"], 150, "{src}");
    let bad = json!({ "kind": "link", "title": "x", "url": "https://example.org/x", "video": { "duration_seconds": 100, "start": 90, "end": 50 } });
    assert_eq!(
        e.post_json(&t, "/api/studio/sources", Some(bad)).await["error"],
        "invalid_source"
    );

    let body = json!({ "class_id": class_id, "topic": "Romantyczność", "duration": 45, "start_mode": "own_idea",
        "knowledge_level": "new", "sources_mode": "suggest", "source_ids": [src["id"]], "settings": { "pack_scope": ["animation", "quiz"] } });
    let v = e
        .post_json(&t, "/api/studio/designs", Some(body.clone()))
        .await;
    let url = format!("/api/studio/designs/{}", v["id"].as_str().unwrap());
    e.drain().await;
    e.post_json(&t, &format!("{url}/approve"), None).await;
    e.drain().await;
    let v = e.get_json(&t, &url).await;
    let kinds: Vec<&str> = v["materials"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["kind"].as_str().unwrap())
        .collect();
    assert_eq!(
        (v["status"].clone(), kinds),
        (json!("materials_ready"), vec!["quiz", "animation"]),
        "{v}"
    );
    let anim = e.material(&t, &url, "animation").await;
    assert_eq!(anim["content"]["scenes"].as_array().unwrap().len(), 6);
    let (st, ct, _) = e.bytes(&t, &format!("{url}/export/animacja.docx")).await;
    assert_eq!((st.as_u16(), ct.contains("wordprocessingml")), (200, true));
    e.post_json(
        &t,
        &format!("{url}/materials/animation/item-regenerate"),
        Some(json!({ "path": "/scenes/2" })),
    )
    .await;
    e.drain().await;
    let anim = e.material(&t, &url, "animation").await;
    assert!(
        anim["content"]["scenes"][2]["narration"]
            .as_str()
            .unwrap()
            .contains("nowa wersja")
    );

    let checks = e.get_json(&t, &format!("{url}/checks")).await;
    let anim_errors: Vec<_> = checks["checks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["kind"] == "animation" && c["level"] == "error")
        .collect();
    assert!(
        anim_errors.is_empty(),
        "scenes with narration are complete: {anim_errors:?}"
    );
    assert!(
        checks["checks"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["code"] == "video_unchecked"),
        "{checks}"
    );
    let sid = src["id"].as_str().unwrap();
    let video = json!({ "video": { "duration_seconds": 300, "start": 60, "end": 150, "checked_on": "2026-09-30" } });
    assert_eq!(
        e.put_json(&t, &format!("/api/studio/sources/{sid}/video"), video)
            .await["ok"],
        true
    );
    let checks = e.get_json(&t, &format!("{url}/checks")).await;
    assert!(
        !checks["checks"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["code"] == "video_unchecked")
    );

    let mut cfg = (*e.state.config).clone();
    cfg.multimedia = false;
    e.state.config = Arc::new(cfg);
    e.router = api::router(e.state.clone());
    assert_eq!(
        e.post_json(&t, "/api/studio/designs", Some(body)).await["error"],
        "invalid_design"
    );
    assert_eq!(
        e.get_json(&t, "/api/meta/features").await["multimedia"],
        false
    );
}

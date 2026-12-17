//! 2026-11-10 (kit rehearsal): generation jobs wait while the gateway or its model is not
//! available yet (first start: Bielik downloading or loading) instead of failing at once.

mod common;

use api::generation::worker::{Step, step};
use common::{d, env};

#[tokio::test]
async fn test_jobs_wait_while_the_gateway_or_model_is_unavailable() {
    // 2026-11-10 (kit rehearsal): the first fill was clicked while Bielik was still downloading
    // and all ten jobs failed at once; now they go back to the queue and the worker waits.
    let e = env(d(2026, 10, 1)).await;
    let (t, class_id) = e.polish_class("tr3").await;
    let pid = e.ready_programme(&t, &class_id, 0).await;
    e.post_json(&t, &format!("/api/programmes/{pid}/fill"), None)
        .await;
    let mut down = e.state.clone();
    let mut config = (*down.config).clone();
    config.gateway_url = "http://127.0.0.1:9".into();
    down.config = std::sync::Arc::new(config);
    assert_eq!(step(&down).await.unwrap(), Step::Waiting);
    let p = e
        .get_json(&t, &format!("/api/classes/{class_id}/programme"))
        .await;
    let first = p["jobs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|j| j["stage"] == "fill" && j["unit_index"] == 1)
        .unwrap()
        .clone();
    assert_eq!(first["status"], "queued", "{first}");
    // With the gateway back, the same jobs run to the end.
    e.drain().await;
    let p = e
        .get_json(&t, &format!("/api/classes/{class_id}/programme"))
        .await;
    assert!(
        p["jobs"]
            .as_array()
            .unwrap()
            .iter()
            .all(|j| j["status"] == "done"),
        "{p}"
    );
}

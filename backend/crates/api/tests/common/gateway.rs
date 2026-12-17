//! Spawns an in-process LLM gateway (mock provider) on a random local port.

use chrono::NaiveDate;
use licence::KeyRing;
use std::sync::{Arc, Mutex};

/// Start the gateway; returns its base URL. `own_base`: where own-key providers are (Phase 21).
pub async fn spawn(
    public_key: &str,
    today: Arc<Mutex<NaiveDate>>,
    own_base: Option<String>,
) -> String {
    let g = gateway::Gateway {
        keys: Arc::new(KeyRing::parse(&format!("test:{public_key}")).unwrap()),
        provider: Arc::new(llm::Provider::Mock),
        today: Arc::new(move || *today.lock().unwrap()),
        budget: Arc::new(gateway::budget::Budget::new(u64::MAX)),
        models_dir: None,
        progress: Default::default(),
        own_keys: true,
        own: Default::default(),
        own_base,
    };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, gateway::router(g)).await.unwrap() });
    format!("http://{addr}")
}

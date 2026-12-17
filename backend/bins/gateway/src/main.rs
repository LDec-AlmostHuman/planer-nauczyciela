//! Gateway server binary. `gateway healthcheck` probes `/healthz` for docker.

use anyhow::{Context, Result};
use gateway::Gateway;
use licence::KeyRing;
use llm::{Provider, ProviderConfig};
use std::io::{Read, Write};
use std::sync::Arc;

fn env(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn healthcheck(port: &str) -> Result<()> {
    let mut s = std::net::TcpStream::connect(format!("127.0.0.1:{port}"))?;
    s.write_all(b"GET /healthz HTTP/1.0\r\nHost: localhost\r\n\r\n")?;
    let mut buf = String::new();
    s.read_to_string(&mut buf)?;
    anyhow::ensure!(buf.contains(" 200 "), "unhealthy");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let port = env("PORT", "5192");
    if std::env::args().nth(1).as_deref() == Some("healthcheck") {
        return healthcheck(&port);
    }
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new(env("RUST_LOG", "info")))
        .init();
    let config = ProviderConfig {
        kind: env("LLM_PROVIDER", "mock"),
        base_url: env("LLM_BASE_URL", "https://api.anthropic.com"),
        api_key: env("LLM_API_KEY", ""),
        models: [
            env("LLM_MODEL_OUTLINE", "claude-opus-5-5"),
            env("LLM_MODEL_LESSONS", "claude-sonnet-5-5"),
            env("LLM_MODEL_BULK", "claude-haiku-5-5"),
        ],
        // Phase 15: a local Bielik on a laptop CPU can need well over 10 minutes per material.
        timeout_secs: env("LLM_TIMEOUT_SECS", "600").parse().unwrap_or(600),
        json_mode: llm::JsonMode::parse(&env("LLM_JSON_MODE", "true")),
    };
    let provider = Provider::from_config(&config).context("LLM provider")?;
    let keys =
        KeyRing::parse(&env("PORTAL_LICENCE_PUBKEYS", "")).context("PORTAL_LICENCE_PUBKEYS")?;
    tracing::info!(
        provider = provider.name(),
        keys = keys.len(),
        "gateway starting"
    );
    let g = Gateway {
        keys: Arc::new(keys),
        provider: Arc::new(provider),
        today: Arc::new(|| chrono::Local::now().date_naive()),
        budget: Arc::new(gateway::budget::Budget::new(
            env("GATEWAY_DAILY_TOKENS", "5000000")
                .parse()
                .unwrap_or(5_000_000),
        )),
        models_dir: std::env::var("MODELS_DIR")
            .ok()
            .filter(|d| !d.is_empty())
            .map(Into::into),
        progress: Default::default(),
        // Phase 21: on in the kit and on the hosted gateway; off keeps only the gateway's model.
        own_keys: env("ALLOW_OWN_KEYS", "false") == "true",
        own: Default::default(),
        own_base: None,
    };
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await?;
    axum::serve(listener, gateway::router(g)).await?;
    Ok(())
}

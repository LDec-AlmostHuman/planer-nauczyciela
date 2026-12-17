//! Portal server. `portal` serves the app; `portal healthcheck` probes `/healthz` for docker
//! (the slim runtime image has no curl).

use anyhow::{Context, Result};
use api::{AppConfig, AppState};
use chrono::{Local, NaiveDate};
use licence::KeyRing;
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
    anyhow::ensure!(
        buf.starts_with("HTTP/1.0 200") || buf.starts_with("HTTP/1.1 200"),
        "unhealthy"
    );
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let port = env("PORT", "5190");
    if std::env::args().nth(1).as_deref() == Some("healthcheck") {
        return healthcheck(&port);
    }
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new(env("RUST_LOG", "info")))
        .init();

    let owner = db::connect(&std::env::var("DATABASE_URL").context("DATABASE_URL")?, 2).await?;
    db::migrate(&owner).await.context("migrations")?;
    owner.close().await;
    let pool = db::connect(
        &std::env::var("APP_DATABASE_URL").context("APP_DATABASE_URL")?,
        16,
    )
    .await?;

    let keys =
        KeyRing::parse(&env("PORTAL_LICENCE_PUBKEYS", "")).context("PORTAL_LICENCE_PUBKEYS")?;
    if keys.is_empty() {
        tracing::warn!("no licence public keys configured - every school stays locked");
    }
    // Dev/demo only: pretend today is another date to show warnings and locked mode.
    let fake: Option<NaiveDate> = std::env::var("PORTAL_FAKE_TODAY")
        .ok()
        .and_then(|v| v.parse().ok());
    if let Some(d) = fake {
        tracing::warn!(%d, "PORTAL_FAKE_TODAY is set - not for production");
    }
    let config = AppConfig {
        version: env("APP_VERSION", "1"),
        build: env("APP_BUILD", "001"),
        static_dir: env("STATIC_DIR", "/app/static"),
        cookie_secure: env("COOKIE_SECURE", "false") == "true",
        session_hours: env("SESSION_HOURS", "12").parse().unwrap_or(12),
        gateway_url: env("GATEWAY_URL", "http://gateway:5192"),
        demo_accounts: api::DemoAccount::parse_list(&env("PORTAL_DEMO_ACCOUNTS", "")),
        // COMPLIANCE-REVIEW: CR-04 - student input stays off unless explicitly enabled.
        student_input: env("FEATURE_STUDENT_INPUT", "false") == "true",
        // COMPLIANCE-REVIEW: CR-03, CR-01, CR-02 - multimedia, roster and grading stay off unless enabled.
        multimedia: env("FEATURE_MULTIMEDIA", "false") == "true",
        roster: env("FEATURE_STUDENT_ROSTER", "false") == "true",
        grading: env("FEATURE_GRADING", "false") == "true"
            && env("FEATURE_STUDENT_ROSTER", "false") == "true",
        kit: env("KIT_MODE", "false") == "true",
        plan_tracking: env("FEATURE_PLAN_TRACKING", "false") == "true",
        // Phase 22 (D3) / Phase 23: the pupils' module - lessons shared with a class code.
        pupil_module: env("FEATURE_PUPIL_MODULE", "false") == "true",
        // Phase 23 Stage 2: homework - pupils by register number and PIN; needs the module.
        homework: env("FEATURE_HOMEWORK", "false") == "true"
            && env("FEATURE_PUPIL_MODULE", "false") == "true",
        // Phase 23 Stage 3: adapting to each pupil - needs the numbers and PINs of Stage 2.
        adaptation: env("FEATURE_ADAPTATION", "false") == "true"
            && env("FEATURE_HOMEWORK", "false") == "true"
            && env("FEATURE_PUPIL_MODULE", "false") == "true",
        pupil_base_url: env("PUPIL_BASE_URL", "").trim_end_matches('/').to_string(),
        ai_key_secret: env("AI_KEY_SECRET", ""),
        kit_ai: env("KIT_AI", "local"),
    };
    if !config.demo_accounts.is_empty() {
        tracing::warn!("PORTAL_DEMO_ACCOUNTS is set - demo logins are shown on the login page");
    }
    let state = AppState {
        db: pool,
        keys: Arc::new(keys),
        config: Arc::new(config),
        today: Arc::new(move || fake.unwrap_or_else(|| Local::now().date_naive())),
        http: reqwest::Client::builder()
            // Phase 15: must exceed the gateway's LLM_TIMEOUT_SECS (local Bielik on a laptop).
            .timeout(std::time::Duration::from_secs(
                env("GATEWAY_TIMEOUT_SECS", "900").parse().unwrap_or(900),
            ))
            .build()?,
        fonts: match export::Fonts::load(&env("FONT_DIR", "/usr/share/fonts/truetype/dejavu")) {
            Ok(f) => Some(Arc::new(f)),
            Err(e) => {
                tracing::warn!(error = %e, "PDF export disabled");
                None
            }
        },
        limits: Default::default(),
    };
    tokio::spawn(api::generation::worker::run(state.clone()));
    // Phase 23 Stage 1 (the kit in a classroom): a second, pupils-only listener - the pupils'
    // pages and their API, nothing of the teacher's - that the class's Wi-Fi may reach while the
    // teacher's portal stays on the laptop. Set by the kit's class mode (`PUPIL_LISTEN`).
    let pupil_listen = env("PUPIL_LISTEN", "");
    if !pupil_listen.is_empty() {
        let pupils = tokio::net::TcpListener::bind(&pupil_listen).await?;
        let app = api::pupil_router(state.clone())
            .into_make_service_with_connect_info::<std::net::SocketAddr>();
        tracing::info!(%pupil_listen, "pupils' pages listening");
        tokio::spawn(async move {
            if let Err(e) = axum::serve(pupils, app).await {
                tracing::error!(error = %e, "pupils' listener stopped");
            }
        });
    }
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await?;
    tracing::info!(%port, "portal listening");
    axum::serve(
        listener,
        api::router(state).into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await?;
    Ok(())
}

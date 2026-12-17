//! Test harness: a fresh database per test on the dev Postgres, a dev signing key and helpers
//! to call the router in-process.

#![allow(dead_code)]

pub mod cleanup;
pub mod gateway;
pub mod homework;
pub mod http;
pub mod plan;
pub mod studio;

use api::{AppConfig, AppState};
use axum::Router;
use axum::http::StatusCode;
use chrono::{NaiveDate, Utc};
use ed25519_dalek::SigningKey;
use licence::keys::parse_signing_key;
use licence::{KeyRing, LicenceKind, LicencePayload, generate_keypair, sign_payload};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

/// One isolated test environment.
pub struct Env {
    pub state: AppState,
    pub router: Router,
    pub owner: db::Db,
    pub app: db::Db,
    pub key: SigningKey,
    pub today: Arc<Mutex<NaiveDate>>,
}

fn url_with_db(url: &str, db: &str) -> String {
    let base = url.rsplit_once('/').map(|(b, _)| b).unwrap_or(url);
    format!("{base}/{db}")
}

/// Create a fresh database, migrate it and build the router.
pub async fn env(today: NaiveDate) -> Env {
    env_with(today, None).await
}

/// Phase 21: as `env`, with the gateway's own-key providers at `own_base` (a mock provider).
pub async fn env_with(today: NaiveDate, own_base: Option<String>) -> Env {
    let owner_url = std::env::var("DATABASE_URL").expect("DATABASE_URL");
    let app_url = std::env::var("APP_DATABASE_URL").expect("APP_DATABASE_URL");
    let name = cleanup::name();
    let admin = db::connect(&owner_url, 1).await.unwrap();
    cleanup::drop_old(&admin).await;
    sqlx::query(&format!("CREATE DATABASE {name}"))
        .execute(&admin)
        .await
        .unwrap();
    sqlx::query(&format!("GRANT CONNECT ON DATABASE {name} TO portal_app"))
        .execute(&admin)
        .await
        .unwrap();
    admin.close().await;
    let owner = db::connect(&url_with_db(&owner_url, &name), 2)
        .await
        .unwrap();
    db::migrate(&owner).await.unwrap();
    let app = db::connect(&url_with_db(&app_url, &name), 4).await.unwrap();
    let (private, public) = generate_keypair();
    let keys = KeyRing::parse(&format!("test:{public}")).unwrap();
    let today = Arc::new(Mutex::new(today));
    let gateway_url = gateway::spawn(&public, today.clone(), own_base).await;
    let t = today.clone();
    let state = AppState {
        db: app.clone(),
        keys: Arc::new(keys),
        config: Arc::new(AppConfig {
            version: "1".into(),
            build: "001".into(),
            static_dir: "/nonexistent".into(),
            cookie_secure: false,
            session_hours: 1,
            gateway_url,
            demo_accounts: vec![],
            student_input: true,
            multimedia: true,
            roster: true,
            grading: true,
            kit: false,
            plan_tracking: true,
            pupil_module: true,
            homework: true,
            adaptation: true,
            pupil_base_url: String::new(),
            ai_key_secret: "test-secret-for-own-ai-keys".into(),
            kit_ai: "local".into(),
        }),
        today: Arc::new(move || *t.lock().unwrap()),
        http: reqwest::Client::new(),
        fonts: export::Fonts::load("/usr/share/fonts/truetype/dejavu")
            .ok()
            .map(Arc::new),
        limits: Default::default(),
    };
    Env {
        state: state.clone(),
        router: api::router(state),
        owner,
        app,
        key: parse_signing_key(&private).unwrap(),
        today,
    }
}

pub fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

impl Env {
    /// The server's day from now on.
    pub fn set_today(&self, day: NaiveDate) {
        *self.today.lock().unwrap() = day;
    }

    /// Phase 23: the same environment with another configuration (a feature switched off).
    pub fn with_config(mut self, f: impl FnOnce(&mut AppConfig)) -> Env {
        let mut c = (*self.state.config).clone();
        f(&mut c);
        self.state.config = Arc::new(c);
        self.router = api::router(self.state.clone());
        self
    }

    /// Create a school with an admin; returns (school_id, admin password).
    pub async fn school(&self, name: &str, admin_email: &str) -> (Uuid, String) {
        let mut tx = db::system_tx(&self.owner).await.unwrap();
        let s = db::schools::create(&mut tx, name).await.unwrap();
        let pw = "admin-password-1".to_string();
        let hash = api::auth::password::hash(&pw).unwrap();
        let new = db::users::NewUser {
            school_id: Some(s.id),
            email: admin_email,
            full_name: "Admin",
            role: domain::Role::SchoolAdmin,
            password_hash: &hash,
            must_change_password: false,
        };
        db::users::create(&mut tx, &new).await.unwrap();
        tx.commit().await.unwrap();
        (s.id, pw)
    }

    /// Create an extra user with a known password; returns the password.
    pub async fn user(&self, school_id: Uuid, email: &str, role: domain::Role) -> String {
        let mut tx = db::system_tx(&self.owner).await.unwrap();
        let pw = "user-password-1".to_string();
        let hash = api::auth::password::hash(&pw).unwrap();
        let new = db::users::NewUser {
            school_id: Some(school_id),
            email,
            full_name: email,
            role,
            password_hash: &hash,
            must_change_password: false,
        };
        db::users::create(&mut tx, &new).await.unwrap();
        tx.commit().await.unwrap();
        pw
    }

    /// Install a 2026/27 licence for a school through the admin API.
    pub async fn licence(&self, school_id: Uuid, admin_cookie: &str) {
        let code = self.code(school_id, d(2026, 9, 1), d(2027, 6, 25), 0);
        let body = serde_json::json!({ "code": code });
        let (st, _, _) = self
            .call("POST", "/api/licence", Some(admin_cookie), Some(body))
            .await;
        assert_eq!(st, StatusCode::OK);
    }

    /// Sign an activation code.
    pub fn code(
        &self,
        school_id: Uuid,
        from: NaiveDate,
        to: NaiveDate,
        max_teachers: u32,
    ) -> String {
        self.code_as(
            school_id,
            from,
            to,
            max_teachers,
            licence::LicenceHolder::School,
        )
    }

    /// Phase 24 E: sign an activation code of the given holder (a school or a teacher).
    pub fn code_as(
        &self,
        school_id: Uuid,
        from: NaiveDate,
        to: NaiveDate,
        max_teachers: u32,
        holder: licence::LicenceHolder,
    ) -> String {
        let p = LicencePayload {
            v: 1,
            licence_id: Uuid::new_v4(),
            key_id: "test".into(),
            school_id,
            school_name: "Szkoła testowa".into(),
            kind: LicenceKind::SchoolYear,
            valid_from: from,
            valid_to: to,
            max_teachers,
            holder,
            issued_at: Utc::now(),
        };
        sign_payload(&p, &self.key)
    }
}

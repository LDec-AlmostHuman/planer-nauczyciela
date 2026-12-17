//! Shared application state and configuration.

use chrono::NaiveDate;
use db::Db;
use licence::KeyRing;
use std::sync::Arc;

/// Runtime configuration (from environment, never compiled in).
#[derive(Debug, Clone)]
pub struct AppConfig {
    /// Version shown in the build badge, e.g. "1".
    pub version: String,
    /// Build number shown in the build badge, e.g. "001".
    pub build: String,
    /// Directory with the built SPA.
    pub static_dir: String,
    /// Mark session cookies `Secure` (set when served over HTTPS).
    pub cookie_secure: bool,
    /// Session lifetime in hours.
    pub session_hours: i64,
    /// Base URL of the LLM gateway.
    pub gateway_url: String,
    /// Demo accounts shown on the login page (testing only; empty in production).
    pub demo_accounts: Vec<DemoAccount>,
    /// Co-creation with students (Phase 11). COMPLIANCE-REVIEW: CR-04 - off by default, on only
    /// where the school agreed and (until the lawyer answers L01/L14) in the demo.
    pub student_input: bool,
    /// Animation and video metadata (Phase 12). COMPLIANCE-REVIEW: CR-03 - off by default.
    pub multimedia: bool,
    /// Class roster with names and needs (Phase 12). COMPLIANCE-REVIEW: CR-01 - off by default.
    pub roster: bool,
    /// Grading (Phase 12, needs the roster). COMPLIANCE-REVIEW: CR-02 - off by default.
    pub grading: bool,
    /// Laptop kit (Phase 15): status lights for the local services in the header.
    pub kit: bool,
    /// Plan tracking in the UI (Phase 10 statuses, reserve, lost slots, dates, weekly timetable).
    /// Phase 16 (the pilot teacher): off by default - schools already keep this in their own planner and
    /// e-register; it returns with the separate planning module.
    pub plan_tracking: bool,
    /// Phase 22 (D3): the pupils' module of Phase 23 (lessons shared with a class code, status
    /// "Udostępniona"). Phase 23 Stage 1 builds it; off unless `FEATURE_PUPIL_MODULE` is set.
    pub pupil_module: bool,
    /// Phase 23 Stage 2: homework and timed work, pupils signing in with their register number
    /// and a PIN (`FEATURE_HOMEWORK`, only together with the pupils' module).
    pub homework: bool,
    /// Phase 23 Stage 3: adapting lessons to each pupil - the zalecenia per register number, the
    /// pupils' own choices, their own versions (`FEATURE_ADAPTATION`, only together with homework).
    pub adaptation: bool,
    /// Phase 23 Stage 1: the address pupils open the class code's link at (`PUPIL_BASE_URL`),
    /// when it is not the one the teacher uses - the kit in a classroom gives the laptop's
    /// address in the school's network. Empty: the teacher's own address.
    pub pupil_base_url: String,
    /// Phase 21: secret the teachers' and schools' own AI keys are encrypted with
    /// (`AI_KEY_SECRET`); empty - own keys cannot be stored, only the gateway's model runs.
    pub ai_key_secret: String,
    /// Phase 21 (kit): the assistant chosen at the first start - `local` (Bielik on this
    /// computer) or `cloud` (Claude / OpenAI with an own key; no model was downloaded).
    pub kit_ai: String,
}

/// A demo login shown on the login page when `PORTAL_DEMO_ACCOUNTS` is set.
#[derive(Debug, Clone, serde::Serialize)]
pub struct DemoAccount {
    /// Label, e.g. "Administrator szkoły".
    pub label: String,
    /// Login e-mail.
    pub email: String,
    /// Password.
    pub password: String,
}

impl DemoAccount {
    /// Parse `label|email|password;label|email|password`.
    pub fn parse_list(spec: &str) -> Vec<DemoAccount> {
        spec.split(';')
            .filter_map(|e| {
                let mut p = e.splitn(3, '|').map(str::trim);
                match (p.next(), p.next(), p.next()) {
                    (Some(l), Some(m), Some(pw)) if !m.is_empty() && !pw.is_empty() => {
                        Some(DemoAccount {
                            label: l.into(),
                            email: m.into(),
                            password: pw.into(),
                        })
                    }
                    _ => None,
                }
            })
            .collect()
    }
}

/// Clock source, replaceable in tests and for dev demos (`PORTAL_FAKE_TODAY`).
pub type Today = Arc<dyn Fn() -> NaiveDate + Send + Sync>;

/// State shared by all handlers.
#[derive(Clone)]
pub struct AppState {
    /// App-role pool (row-level security applies).
    pub db: Db,
    /// Licence public keys.
    pub keys: Arc<KeyRing>,
    /// Configuration.
    pub config: Arc<AppConfig>,
    /// Current local date.
    pub today: Today,
    /// HTTP client for the gateway.
    pub http: reqwest::Client,
    /// Fonts for PDF exports (`None` when FONT_DIR could not be read).
    pub fonts: Option<Arc<export::Fonts>>,
    /// Rate limiters.
    pub limits: Arc<Limits>,
}

/// Rate limiters shared by all requests.
#[derive(Debug)]
pub struct Limits {
    /// Failed logins per e-mail (10 per 15 minutes).
    pub login_email: crate::ratelimit::RateLimiter,
    /// Login attempts per client IP (30 per 15 minutes).
    pub login_ip: crate::ratelimit::RateLimiter,
    /// Public API requests per key (120 per minute).
    pub api_key: crate::ratelimit::RateLimiter,
    /// Anonymous student answers per client IP (10 per 10 minutes, Phase 11).
    pub student_answers: crate::ratelimit::RateLimiter,
    /// Phase 23: pupils' pages per client IP (600 per minute - a class behind one school
    /// address, or behind the kit's network, opens them at once).
    pub pupil_pages: crate::ratelimit::RateLimiter,
    /// Phase 23: wrong class codes per client IP (60 per 10 minutes, against guessing).
    pub pupil_codes: crate::ratelimit::RateLimiter,
    /// Phase 23 Stage 2: wrong PINs per client IP (30 per 15 minutes).
    pub pupil_pins: crate::ratelimit::RateLimiter,
    /// Phase 23 Stage 2: wrong PINs per register number of a class (5 per 15 minutes - a 4-digit
    /// PIN cannot be guessed online).
    pub seat_pins: crate::ratelimit::RateLimiter,
}

impl Default for Limits {
    fn default() -> Self {
        use crate::ratelimit::RateLimiter;
        use std::time::Duration;
        Self {
            login_email: RateLimiter::new(10, Duration::from_secs(900)),
            login_ip: RateLimiter::new(30, Duration::from_secs(900)),
            api_key: RateLimiter::new(120, Duration::from_secs(60)),
            student_answers: RateLimiter::new(10, Duration::from_secs(600)),
            pupil_pages: RateLimiter::new(600, Duration::from_secs(60)),
            pupil_codes: RateLimiter::new(60, Duration::from_secs(600)),
            pupil_pins: RateLimiter::new(30, Duration::from_secs(900)),
            seat_pins: RateLimiter::new(5, Duration::from_secs(900)),
        }
    }
}

//! Shared setup of the gateway tests: a licence pair and an outline task.

// Phase 22: not every test file uses every helper (`chat.rs` has no outline task).
#![allow(dead_code)]

use chrono::{NaiveDate, Utc};
use domain::generation::{ClassContext, OutlineTask};
use gateway::Gateway;
use licence::keys::parse_signing_key;
use licence::{KeyRing, LicenceKind, LicencePayload, generate_keypair, sign_payload};
use llm::Provider;
use std::sync::Arc;

pub fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

pub fn setup(today: NaiveDate) -> (Gateway, String, String) {
    let (private, public) = generate_keypair();
    let key = parse_signing_key(&private).unwrap();
    let payload = LicencePayload {
        v: 1,
        licence_id: uuid::Uuid::new_v4(),
        key_id: "k".into(),
        school_id: uuid::Uuid::new_v4(),
        school_name: "Szkoła".into(),
        kind: LicenceKind::SchoolYear,
        valid_from: d(2026, 9, 1),
        valid_to: d(2027, 6, 25),
        max_teachers: 0,
        holder: licence::LicenceHolder::School,
        issued_at: Utc::now(),
    };
    let good = sign_payload(&payload, &key);
    let (other_private, _) = generate_keypair();
    let forged = sign_payload(&payload, &parse_signing_key(&other_private).unwrap());
    let g = Gateway {
        keys: Arc::new(KeyRing::parse(&format!("k:{public}")).unwrap()),
        provider: Arc::new(Provider::Mock),
        today: Arc::new(move || today),
        budget: Arc::new(gateway::budget::Budget::new(u64::MAX)),
        models_dir: None,
        progress: Default::default(),
        own_keys: true,
        own: Default::default(),
        own_base: None,
    };
    (g, good, forged)
}

pub fn task() -> String {
    let t = OutlineTask {
        context: ClassContext {
            subject: "marketing_reklama".into(),
            subject_name: None,
            school_type: "technikum".into(),
            study_form: "dzienna".into(),
            grade: 4,
            qualification: Some("pgf08".into()),
            profile: None,
            school_year: "2026/2027".into(),
            graduating: true,
            first_date: d(2026, 9, 1),
            last_date: d(2027, 4, 30),
            slot_periods: (0..121).map(|i| i / 4 + 1).collect(),
            period_kind: "week".into(),
            profile_kind: None,
            extended: false,
            homework: false,
            podstawa: vec![],
            podstawa_sections: vec![],
            podstawa_readings: vec![],
            podstawa_this_year: false,
        },
        prompt: "Przygotuj do PGF.08".into(),
    };
    serde_json::to_string(&t).unwrap()
}

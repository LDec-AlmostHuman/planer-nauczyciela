//! Audit aid (2026-11-10): match the podstawa requirements again for an existing plan, with the
//! configured model, and print the codes per lesson - to check `requirements_map` on real output
//! without writing the lessons again. Reads the portal's programme (`/api/classes/{id}/programme`),
//! plan (`/api/programmes/{id}/plan`) and the podstawa import file.
//!
//! `cargo run -p pipeline --example remap -- programme.json plan.json podstawa.json PGF.08. [units]`
//! with the gateway's `LLM_*` variables set (e.g. `LLM_PROVIDER=openai LLM_BASE_URL=http://model:8080
//! LLM_JSON_MODE=schema`). `units`: comma-separated unit numbers (default: all).

use chrono::NaiveDate;
use domain::generation::{ClassContext, LessonDraft, Unit};
use domain::plan::curriculum::OfficialRequirement;
use llm::{JsonMode, Provider, ProviderConfig};
use serde_json::Value;

fn env(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.into())
}

fn read(path: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).expect(path)).expect(path)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new(env("RUST_LOG", "warn")))
        .with_writer(std::io::stderr)
        .init();
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (programme, plan, podstawa) = (read(&a[0]), read(&a[1]), read(&a[2]));
    let only: Vec<u32> = a
        .get(4)
        .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_default();
    let official: Vec<OfficialRequirement> =
        serde_json::from_value(podstawa["requirements"].clone()).unwrap();
    let list: Vec<OfficialRequirement> = official
        .into_iter()
        .filter(|r| r.code.starts_with(a[3].as_str()))
        .collect();
    // Phase 25 step 10: the headings, as the portal gives them (a long list's areas come first).
    let sections: Vec<domain::plan::curriculum::Section> =
        serde_json::from_value(podstawa["sections"].clone()).unwrap_or_default();
    let sections = domain::plan::official::sections_for_class(&sections, &list);
    let day = NaiveDate::from_ymd_opt(2026, 9, 1).unwrap();
    let c = ClassContext {
        subject: env("CLASS_SUBJECT", "marketing_reklama"),
        subject_name: None,
        school_type: env("CLASS_SCHOOL_TYPE", "technikum"),
        study_form: "dzienna".into(),
        grade: env("CLASS_GRADE", "2").parse().unwrap_or(2),
        qualification: Some(env("CLASS_QUALIFICATION", "pgf08")),
        profile: std::env::var("CLASS_PROFILE").ok(),
        school_year: "2026/2027".into(),
        graduating: false,
        first_date: day,
        last_date: day,
        slot_periods: vec![],
        period_kind: "week".into(),
        profile_kind: None,
        extended: false,
        homework: false,
        podstawa: list,
        podstawa_sections: sections,
        podstawa_readings: vec![],
        podstawa_this_year: false,
    };
    let p = Provider::from_config(&ProviderConfig {
        kind: env("LLM_PROVIDER", "mock"),
        base_url: env("LLM_BASE_URL", "http://model:8080"),
        api_key: env("LLM_API_KEY", ""),
        models: [0, 1, 2].map(|_| env("LLM_MODEL_LESSONS", "bielik")),
        timeout_secs: 3600,
        json_mode: JsonMode::parse(&env("LLM_JSON_MODE", "schema")),
    })
    .unwrap();
    let units: Vec<Unit> = serde_json::from_value(programme["outline"]["units"].clone()).unwrap();
    let lessons = plan["lessons"].as_array().unwrap();
    for unit in units
        .iter()
        .filter(|u| only.is_empty() || only.contains(&u.index))
    {
        let drafts: Vec<LessonDraft> = lessons
            .iter()
            .filter(|l| l["unit_index"] == unit.index)
            .map(|l| serde_json::from_value(l.clone()).unwrap())
            .collect();
        let started = std::time::Instant::now();
        let (codes, usage) = pipeline::requirements_map::run_map(&p, &c, unit, &drafts)
            .await
            .unwrap();
        let topics: Vec<String> = drafts.iter().map(|d| d.topic.clone()).collect();
        let tags = pipeline::requirements_map::tags(&topics, &codes, &c.podstawa);
        println!(
            "## Dział {} \"{}\" - {} s, {} output tokens",
            unit.index,
            unit.title,
            started.elapsed().as_secs(),
            usage.output_tokens
        );
        for (d, t) in drafts.iter().zip(tags) {
            let list: Vec<String> = t
                .iter()
                .map(|r| format!("{} {}", r.code.clone().unwrap_or_default(), &r.stage[..1]))
                .collect();
            println!("{} | {}", d.topic, list.join(", "));
        }
    }
}

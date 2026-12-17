//! Audit aid (2026-12-11, Phase 25 prompt budget): one studio lesson proposal for a polski LO class
//! with the official list, sent to the configured model - to check on a real model that the
//! narrowed prompt fits its context and that the requirement codes come from the shown list.
//!
//! `cargo run -p pipeline --example studio_once -- podstawa.json "I.1.4,I.1.10" "Inwokacja - …"`
//! with the gateway's `LLM_*` variables set (e.g. `LLM_PROVIDER=openai LLM_BASE_URL=http://model:8080
//! LLM_JSON_MODE=schema`); `EXTENDED=0` for zakres podstawowy. Prints the prompt's size, the
//! token usage and each proposal's requirements, marking codes outside the class's list.

use domain::plan::curriculum::CurriculumFile;
use domain::studio::{ClassProfile, DesignInput, DesignSettings, DesignTask, StudioContext};
use llm::{JsonMode, Provider, ProviderConfig};

fn env(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.into())
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new(env("RUST_LOG", "warn")))
        .with_writer(std::io::stderr)
        .init();
    let a: Vec<String> = std::env::args().skip(1).collect();
    let file: CurriculumFile =
        serde_json::from_str(&std::fs::read_to_string(&a[0]).expect("podstawa")).expect("podstawa");
    let extended = env("EXTENDED", "1") == "1";
    let list = domain::plan::official::for_class(
        &file.requirements,
        None,
        extended,
        file.extended_standalone,
    );
    let focus: Vec<String> = a[1]
        .split(',')
        .filter(|c| !c.is_empty())
        .map(str::to_string)
        .collect();
    // The lesson's own plan codes: the first `LESSON_CODES` (default 2) of the dział's.
    let own: usize = env("LESSON_CODES", "2").parse().unwrap_or(2);
    let lesson: Vec<String> = focus.iter().take(own).cloned().collect();
    let profile = ClassProfile {
        extended,
        ..Default::default()
    };
    let task = DesignTask {
        context: StudioContext {
            subject: file.subject.clone(),
            subject_name: None,
            school_type: file.school_type.clone(),
            grade: 4,
            qualification: None,
            graduating: true,
            profile,
            podstawa: list.clone(),
            podstawa_sections: file.sections.clone(),
            podstawa_readings: vec![],
            podstawa_lesson: lesson,
            lesson_reading: None,
            podstawa_focus: focus,
            class_note: None,
        },
        input: DesignInput {
            class_id: None,
            lesson_id: None,
            subject: Some(file.subject.clone()),
            school_type: Some(file.school_type.clone()),
            grade: Some(4),
            profile: None,
            topic: a[2].clone(),
            duration: 45,
            start_mode: "options".into(),
            knowledge_level: "new".into(),
            sources_mode: "suggest".into(),
            source_ids: vec![],
            settings: DesignSettings::default(),
            notes: String::new(),
            student_input: None,
            clarifications: Vec::new(),
        },
        sources: vec![],
        variants: 1,
        tweak: None,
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
    let started = std::time::Instant::now();
    match pipeline::studio::run_design(&p, &task).await {
        Ok(r) => {
            println!(
                "tokens in {} out {} in {:?}",
                r.usage.input_tokens,
                r.usage.output_tokens,
                started.elapsed()
            );
            for (k, prop) in r.proposals.iter().enumerate() {
                println!("proposal {}: {}", k + 1, prop.title);
                for req in &prop.requirements {
                    let code = req.code.as_deref().unwrap_or("null");
                    let known = list
                        .iter()
                        .any(|r| Some(r.code.as_str()) == req.code.as_deref());
                    let mark = if known || req.code.is_none() {
                        ""
                    } else {
                        "  <- NOT IN THE LIST"
                    };
                    println!("  {code}: {}{mark}", req.text);
                }
            }
        }
        Err(e) => println!("failed after {:?}: {e}", started.elapsed()),
    }
}

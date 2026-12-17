//! Audit aid (2026-12-12, Phase 23 Stage 3 A3): one pupil's version of a ready lesson's study set,
//! sent to the configured model - to check on a real model that the prompts fit its context, that
//! the zalecenia are followed and that the answers pass the checks.
//!
//! `cargo run -p pipeline --example version_once -- data/demo/polski-4a-liceum.json
//! "shorter_texts,step_by_step" "lubi przykłady ze sportu" [note,worksheet]` with the gateway's
//! `LLM_*` variables set (as `studio_once`). Prints each material's time, tokens and what changed
//! against the class's; `OUT=dir` also writes the versions there.

use domain::adapt::version::{
    STUDY_KINDS, VersionLesson, VersionNeeds, VersionTask, of_kind, study_set,
};
use llm::{JsonMode, Provider, ProviderConfig};
use serde_json::Value;

fn env(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.into())
}

fn texts(v: &Value) -> usize {
    match v {
        Value::String(s) => s.chars().count(),
        Value::Array(a) => a.iter().map(texts).sum(),
        Value::Object(o) => o.values().map(texts).sum(),
        _ => 0,
    }
}

fn lists(v: &Value) -> String {
    v.as_object()
        .into_iter()
        .flatten()
        .filter_map(|(k, v)| Some(format!("{k} {}", v.as_array()?.len())))
        .collect::<Vec<_>>()
        .join(", ")
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new(env("RUST_LOG", "warn")))
        .with_writer(std::io::stderr)
        .init();
    let a: Vec<String> = std::env::args().skip(1).collect();
    let demo: Value =
        serde_json::from_str(&std::fs::read_to_string(&a[0]).expect("demo file")).expect("demo");
    let lesson = match &demo["studio"] {
        Value::Array(l) => l[0].clone(),
        l => l.clone(),
    };
    let materials: Vec<(String, Value)> = match &lesson["materials"] {
        Value::Object(o) => o.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
        l => l
            .as_array()
            .into_iter()
            .flatten()
            .map(|m| {
                (
                    m["kind"].as_str().unwrap_or_default().to_string(),
                    m["content"].clone(),
                )
            })
            .collect(),
    };
    let study = study_set(materials.iter().map(|(k, c)| (k.as_str(), c))).expect("study set");
    let pupil = VersionNeeds {
        needs: a[1].split(',').map(str::to_string).collect(),
        note: a.get(2).cloned().unwrap_or_default(),
        choices: None,
    };
    let only = a.get(3).cloned().unwrap_or_default();
    let p = Provider::from_config(&ProviderConfig {
        kind: env("LLM_PROVIDER", "mock"),
        base_url: env("LLM_BASE_URL", "http://model:8080"),
        api_key: env("LLM_API_KEY", ""),
        models: [0, 1, 2].map(|_| env("LLM_MODEL_LESSONS", "bielik")),
        timeout_secs: 3600,
        json_mode: JsonMode::parse(&env("LLM_JSON_MODE", "schema")),
    })
    .unwrap();
    for kind in STUDY_KINDS {
        let Some(source) = of_kind(&study, kind) else {
            continue;
        };
        if !only.is_empty() && !only.split(',').any(|k| k == kind) {
            continue;
        }
        let task = VersionTask {
            lesson: VersionLesson {
                subject: "język polski".into(),
                class: "liceum ogólnokształcące, klasa 4".into(),
                stage: catalog::pl::pupils_stage("lo", 4, true),
                topic: lesson["input"]["topic"]
                    .as_str()
                    .unwrap_or("Inwokacja")
                    .into(),
            },
            kind: kind.into(),
            source: source.clone(),
            pupil: pupil.clone(),
        };
        let started = std::time::Instant::now();
        match pipeline::studio::run_version(&p, &task).await {
            Ok(r) => {
                println!(
                    "{kind}: {:.0?}, tokens in {} out {}\n  class's {} characters ({})\n  pupil's {} characters ({})",
                    started.elapsed(),
                    r.usage.input_tokens,
                    r.usage.output_tokens,
                    texts(source),
                    lists(source),
                    texts(&r.content),
                    lists(&r.content)
                );
                if let Ok(dir) = std::env::var("OUT") {
                    let text = serde_json::to_string_pretty(&r.content).unwrap_or_default();
                    std::fs::write(format!("{dir}/{kind}.json"), text).expect("write");
                }
            }
            Err(e) => println!("{kind}: failed after {:.0?}: {e}", started.elapsed()),
        }
    }
}

//! Audit aid (2026-12-12, Phase 23 Stage 3 A4): the summary "jak się uczy" of made-up pupils, sent
//! to the configured model - to read whether it says what the numbers say.
//!
//! `cargo run -p pipeline --example report_once` with the gateway's `LLM_*` variables set (as
//! `studio_once`).

use chrono::NaiveDate;
use domain::adapt::report::{ReportCheck, ReportLesson, ReportPart, ReportTask, ReportWork};
use domain::adapt::version::VersionNeeds;
use llm::{JsonMode, Provider, ProviderConfig};

fn env(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.into())
}

fn lesson(
    day: u32,
    topic: &str,
    parts: &[(&str, u32, u32)],
    check: Option<(u16, bool, u16)>,
) -> ReportLesson {
    ReportLesson {
        topic: topic.into(),
        day: NaiveDate::from_ymd_opt(2026, 11, day).expect("day"),
        parts: parts
            .iter()
            .map(|(part, seconds, opens)| ReportPart {
                part: part.to_string(),
                seconds: *seconds,
                opens: *opens,
            })
            .collect(),
        check: check.map(|(tries, first, ticked)| ReportCheck {
            tries,
            first_right: Some(first),
            right: tries < 4,
            ticked,
            items: 5,
        }),
        own: false,
    }
}

fn work(title: &str, state: &str, points: Option<u32>, mark: &str, feedback: &str) -> ReportWork {
    ReportWork {
        title: title.into(),
        state: state.into(),
        points,
        max: 10,
        mark: (!mark.is_empty()).then(|| mark.into()),
        feedback: (!feedback.is_empty()).then(|| feedback.into()),
    }
}

fn task(
    needs: &[&str],
    note: &str,
    lessons: Vec<ReportLesson>,
    works: Vec<ReportWork>,
) -> ReportTask {
    ReportTask {
        subject: "Język polski".into(),
        class: "liceum ogólnokształcące, klasa 4".into(),
        pupil: VersionNeeds {
            needs: needs.iter().map(ToString::to_string).collect(),
            note: note.into(),
            choices: None,
        },
        lessons,
        works,
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new(env("RUST_LOG", "warn")))
        .with_writer(std::io::stderr)
        .init();
    let p = Provider::from_config(&ProviderConfig {
        kind: env("LLM_PROVIDER", "mock"),
        base_url: env("LLM_BASE_URL", "http://model:8080"),
        api_key: env("LLM_API_KEY", ""),
        models: [0, 1, 2].map(|_| env("LLM_MODEL_LESSONS", "bielik")),
        timeout_secs: 3600,
        json_mode: JsonMode::parse(&env("LLM_JSON_MODE", "schema")),
    })
    .unwrap();
    let struggles = task(
        &["shorter_texts"],
        "pracuje wolniej po przerwie",
        vec![
            lesson(
                3,
                "Inwokacja - Litwa jako utracona ojczyzna",
                &[
                    ("note", 45, 1),
                    ("examples", 900, 4),
                    ("worksheet", 1500, 3),
                ],
                Some((3, false, 2)),
            ),
            lesson(
                10,
                "Dworek w Soplicowie",
                &[
                    ("note", 30, 1),
                    ("examples", 780, 3),
                    ("worksheet", 1320, 2),
                ],
                Some((2, false, 2)),
            ),
            lesson(
                17,
                "Jacek Soplica - przemiana bohatera",
                &[("examples", 840, 5), ("worksheet", 240, 1)],
                Some((4, false, 1)),
            ),
        ],
        vec![
            work(
                "Sprawdzian - Inwokacja",
                "returned",
                Some(4),
                "dop (2)",
                "Znasz treść utworu. Brakuje cytatów i uzasadnienia.",
            ),
            work("Karta pracy - Soplicowo", "missed", None, "", ""),
        ],
    );
    let fast = task(
        &["step_by_step"],
        "",
        vec![
            lesson(
                3,
                "Inwokacja - Litwa jako utracona ojczyzna",
                &[("note", 600, 2), ("worksheet", 420, 1)],
                Some((1, true, 5)),
            ),
            lesson(
                10,
                "Dworek w Soplicowie",
                &[
                    ("note", 480, 1),
                    ("worksheet", 360, 1),
                    ("presentation", 120, 1),
                ],
                Some((1, true, 5)),
            ),
        ],
        vec![
            work(
                "Sprawdzian - Inwokacja",
                "returned",
                Some(10),
                "cel (6)",
                "Świetna analiza.",
            ),
            work("Karta pracy - Soplicowo", "submitted", Some(9), "", ""),
        ],
    );
    let little = task(
        &[],
        "",
        vec![lesson(
            24,
            "Pan Tadeusz jako epopeja",
            &[("note", 70, 1)],
            None,
        )],
        vec![],
    );
    for (name, t) in [("struggles", struggles), ("fast", fast), ("little", little)] {
        let started = std::time::Instant::now();
        match pipeline::pupil_report::run_report(&p, &t).await {
            Ok(r) => {
                println!(
                    "== {name}: {:.0?}, tokens in {} out {}\n{}",
                    started.elapsed(),
                    r.usage.input_tokens,
                    r.usage.output_tokens,
                    r.draft.summary
                );
                for s in r.draft.suggestions {
                    println!("  {} {}: {}", s.change, s.need, s.reason);
                }
            }
            Err(e) => println!("== {name}: failed after {:.0?}: {e}", started.elapsed()),
        }
    }
}

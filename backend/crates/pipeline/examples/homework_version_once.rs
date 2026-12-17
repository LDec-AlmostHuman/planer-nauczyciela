//! Audit aid (2026-12-12, Phase 23 Stage 3 A5): the tasks of a small sprawdzian reworded for one pupil
//! by the configured model - to check on a real one that the zalecenia are followed, nothing is
//! lost and the key is not given away.
//!
//! `cargo run -p pipeline --example homework_version_once -- "plain_language,step_by_step" "note"`
//! with the gateway's `LLM_*` variables set (as `version_once`). Prints each task beside the class's.

use domain::adapt::task_version::{KIND, of_content, source};
use domain::adapt::version::{VersionLesson, VersionNeeds, VersionTask};
use domain::homework::task::{KeyItem, Task};
use llm::{JsonMode, Provider, ProviderConfig};

fn env(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.into())
}

/// Kind, text, options, the right one, the key.
type Row = (
    &'static str,
    &'static str,
    &'static [&'static str],
    Option<usize>,
    &'static str,
);

const TEST: [Row; 5] = [
    (
        "choice",
        "Który utwór Adama Mickiewicza otwiera tom „Ballady i romanse” i stanowi polemikę z rozprawą Jana Śniadeckiego?",
        &["Świtezianka", "Romantyczność", "Lilije", "Świteź"],
        Some(1),
        "B",
    ),
    (
        "open",
        "Przeczytaj fragment: „Czucie i wiara silniej mówi do mnie / Niż mędrca szkiełko i oko”. Wyjaśnij, jakie dwa \
sposoby poznawania świata przeciwstawia podmiot liryczny, i wskaż, po której stronie się opowiada.",
        &[],
        None,
        "Poznanie rozumowe, naukowe (szkiełko i oko) i poznanie przez uczucie i wiarę; podmiot staje po stronie uczucia.",
    ),
    (
        "open",
        "Przyporządkuj pojęcia do definicji: a) ludowość, b) frenezja, c) orientalizm. Definicje: 1) fascynacja kulturą \
Wschodu, 2) sięganie do wierzeń i podań ludu, 3) nagromadzenie grozy i okrucieństwa.",
        &[],
        None,
        "a-2, b-3, c-1",
    ),
    (
        "calc",
        "Tom „Ballady i romanse” ukazał się w 1822 roku, a „Pan Tadeusz” w 1834 roku. Ile lat dzieli te wydania?",
        &[],
        None,
        "12",
    ),
    (
        "open",
        "Scharakteryzuj bohatera romantycznego na przykładzie dowolnego utworu. Uwzględnij trzy cechy i każdą poprzyj \
przykładem z tekstu.",
        &[],
        None,
        "Np. Gustaw z IV cz. Dziadów: nieszczęśliwa miłość, samotność, bunt przeciw światu rozumu.",
    ),
];

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new(env("RUST_LOG", "warn")))
        .with_writer(std::io::stderr)
        .init();
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize| u16::try_from(i + 1).unwrap_or(0);
    let tasks: Vec<Task> = TEST
        .iter()
        .enumerate()
        .map(|(i, (kind, text, options, _, _))| Task {
            n: n(i),
            kind: (*kind).into(),
            text: (*text).into(),
            options: options.iter().map(ToString::to_string).collect(),
            points: 2,
            steps: vec![],
            hints: vec![],
        })
        .collect();
    let key: Vec<KeyItem> = TEST
        .iter()
        .enumerate()
        .map(|(i, (_, _, _, correct, answer))| KeyItem {
            n: n(i),
            answer: (*answer).into(),
            correct: *correct,
        })
        .collect();
    let all: Vec<u16> = tasks.iter().map(|t| t.n).collect();
    let t = VersionTask {
        lesson: VersionLesson {
            subject: "Język polski".into(),
            class: "liceum ogólnokształcące, klasa 2".into(),
            stage: "Uczniowie: ok. 16-17 lat.\n".into(),
            topic: "Sprawdzian: romantyzm".into(),
        },
        kind: KIND.into(),
        source: source(&tasks, &key, true, &all),
        pupil: VersionNeeds {
            needs: a[0].split(',').map(str::to_string).collect(),
            note: a.get(1).cloned().unwrap_or_default(),
            choices: None,
        },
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
    let start = std::time::Instant::now();
    match pipeline::studio::run_version(&p, &t).await {
        Ok(r) => {
            let (s, u) = (start.elapsed().as_secs(), r.usage);
            println!("{s} s, {} in, {} out\n", u.input_tokens, u.output_tokens);
            for (o, c) in of_content(&r.content).iter().zip(&tasks) {
                let same = if o.instruction == c.text {
                    " (the class's text)"
                } else {
                    ""
                };
                println!("{}. {}{same}\n   class: {}", o.n, o.instruction, c.text);
                for s in &o.steps {
                    println!("   - {s}");
                }
                for h in &o.hints {
                    println!("   ? {h}");
                }
            }
        }
        Err(e) => println!("failed: {e}"),
    }
}

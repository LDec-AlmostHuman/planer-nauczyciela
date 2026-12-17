//! Live progress of the tasks the gateway runs (2026-11-10, user: show that it works and the time
//! left). The portal sends its job id (`x-job-id`); while the task runs, `GET /v1/progress/{id}`
//! with the same licence returns the snapshot: reading or writing, tokens, speed, the lesson being
//! written and the estimated time. Counts only - no content leaves through this endpoint.

use crate::{Gateway, authorize, err};
use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use llm::progress::{Prior, Progress, expect_tokens, measured, scope, seed, snapshot};
use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

/// Running tasks by job id, and the usual answer length per task kind.
#[derive(Default)]
pub struct Registry {
    running: Mutex<HashMap<String, (Uuid, Arc<Progress>)>>,
    typical: Mutex<HashMap<&'static str, u64>>,
    /// Speed, tokens per lesson and reading time last measured per task kind (the next task
    /// starts from them, so the time left shows at once and holds steady between units).
    priors: Mutex<HashMap<&'static str, Prior>>,
}

/// Output tokens of a typical answer before any was measured (Bielik 11B, MS-R1, 2026-11).
fn default_tokens(kind: &str) -> u64 {
    match kind {
        "outline" => 1_500,
        "materials" => 2_500,
        "studio_design" => 2_500,
        "studio_material" => 2_000,
        "studio_version" => 1_500,
        "studio_item" => 600,
        "studio_review" => 800,
        "lesson_suggest" => 450,
        "homework_grade" => 500,
        "pupil_report" => 400,
        _ => 1_000,
    }
}

impl Registry {
    fn typical(&self, kind: &'static str) -> u64 {
        let t = self.typical.lock().unwrap_or_else(|e| e.into_inner());
        t.get(kind).copied().unwrap_or_else(|| default_tokens(kind))
    }

    fn prior(&self, kind: &'static str) -> Prior {
        let p = self.priors.lock().unwrap_or_else(|e| e.into_inner());
        p.get(kind).copied().unwrap_or_default()
    }

    fn learn_prior(&self, kind: &'static str, new: Prior) {
        let mut p = self.priors.lock().unwrap_or_else(|e| e.into_inner());
        let old = p.get(kind).copied().unwrap_or_default();
        p.insert(
            kind,
            Prior {
                tokens_per_item: new.tokens_per_item.or(old.tokens_per_item),
                rate: new.rate.or(old.rate),
                reading_secs: new.reading_secs.or(old.reading_secs),
                map_secs_per_item: new.map_secs_per_item.or(old.map_secs_per_item),
            },
        );
    }

    fn learn(&self, kind: &'static str, tokens: u64) {
        if tokens == 0 {
            return;
        }
        let mut t = self.typical.lock().unwrap_or_else(|e| e.into_inner());
        let old = t.get(kind).copied().unwrap_or_else(|| default_tokens(kind));
        t.insert(kind, (old + tokens) / 2);
    }
}

/// Run `fut` with live progress when the portal sent a job id (`kind` names the task).
pub async fn track<F: Future>(
    g: &Gateway,
    headers: &HeaderMap,
    licence_id: Uuid,
    kind: &'static str,
    fut: F,
) -> F::Output {
    let id = headers
        .get("x-job-id")
        .and_then(|v| v.to_str().ok())
        .filter(|v| !v.is_empty() && v.len() <= 64)
        .map(str::to_string);
    let Some(id) = id else {
        return fut.await;
    };
    let p = Progress::new();
    let reg = &g.progress;
    reg.running
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(id.clone(), (licence_id, p.clone()));
    let (expected, prior) = (reg.typical(kind), reg.prior(kind));
    let out = scope(p.clone(), async {
        expect_tokens(expected);
        seed(prior);
        fut.await
    })
    .await;
    reg.learn(kind, snapshot(&p).tokens);
    reg.learn_prior(kind, measured(&p));
    reg.running
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(&id);
    out
}

/// `GET /v1/progress/{id}`: the running task's snapshot (404 when not running for this licence).
pub(crate) async fn get(
    State(g): State<Gateway>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let lic = match authorize(&g, &headers) {
        Ok(l) => l,
        Err((st, code)) => return err(st, code),
    };
    let found = g
        .progress
        .running
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&id)
        .filter(|(owner, _)| *owner == lic.licence_id)
        .map(|(_, p)| p.clone());
    match found {
        Some(p) => Json(snapshot(&p)).into_response(),
        None => err(StatusCode::NOT_FOUND, "not_running"),
    }
}

//! Live progress of the running generation task (2026-11-10, user: show that it is working and
//! the estimated time - "not a pizza spinning"; quality first, so local models may be slow).
//! The gateway runs a task inside `scope`; the providers stream the answer and report every
//! piece here, the pipeline reports how many items (lessons) the task has and has finished.
//! Outside a scope (tests, CLI) every call is a no-op.

use std::sync::{Arc, Mutex};
use std::time::Instant;

tokio::task_local! {
    static CURRENT: Arc<Progress>;
}

/// Progress of one task; shared between the running task and the progress endpoint.
#[derive(Debug)]
pub struct Progress {
    started: Instant,
    state: Mutex<State>,
}

#[derive(Debug, Default)]
struct State {
    request_started: Option<Instant>,
    first_token: Option<Instant>,
    /// Output tokens of the current request (one streamed piece = one token on local servers).
    tokens: u64,
    /// Output tokens and writing seconds of finished requests.
    tokens_done: u64,
    writing_secs_done: f64,
    /// Reading (prompt) seconds of the last request that started writing.
    reading_secs: Option<f64>,
    /// The same for the labelled steps, and their output tokens (2026-11-10: the requirements
    /// map's short requests with a cached prefix must not become the figures the next unit's
    /// lessons are estimated with - seconds of reading instead of minutes, more tokens per lesson).
    step_reading: Option<f64>,
    step_tokens_done: u64,
    /// Wall time of the labelled steps and the items (lessons) they served: the map's time per
    /// lesson, so the time left of a unit and of the queue includes the matching after the lessons
    /// (2026-11-10 rehearsal: "about 2 h left in total" for a year that took about 4 h).
    label_since: Option<Instant>,
    step_secs_done: f64,
    step_items: u32,
    /// Items (lessons) of the whole task, finished ones, and those of the current request.
    items_total: u32,
    items_done: u32,
    items_request: u32,
    /// Items begun in the current answer: JSON objects opened at `item_depth` (2 = the objects of
    /// a top-level array field, e.g. `{"lessons": [{...}, ...]}`). Key order does not matter -
    /// with a schema grammar llama.cpp writes the keys alphabetically.
    items_seen: u32,
    item_depth: Option<u32>,
    scan: Scan,
    /// Expected output tokens when the task has no items (from earlier answers of its kind).
    expected_tokens: Option<u64>,
    /// What the task does now besides writing its items, e.g. `requirements` (matching the
    /// podstawa to a unit's lessons); the page names it.
    label: Option<&'static str>,
    /// The labelled step's own count, e.g. the lesson whose requirements are matched (1-based) and
    /// the lessons of the unit; (0, 0) when the step is not counted.
    step: (u32, u32),
    /// What earlier tasks of this kind measured - used until this task has its own figures, so
    /// the time left is shown from the start and does not jump between units (rehearsal).
    prior: Prior,
}

impl Progress {
    /// A new task's progress.
    pub fn new() -> Arc<Progress> {
        Arc::new(Progress {
            started: Instant::now(),
            state: Mutex::new(State::default()),
        })
    }

    fn with<R>(&self, f: impl FnOnce(&mut State) -> R) -> R {
        f(&mut self.state.lock().unwrap_or_else(|e| e.into_inner()))
    }
}

/// Run `fut` with `p` as the current task's progress.
pub async fn scope<F: std::future::Future>(p: Arc<Progress>, fut: F) -> F::Output {
    CURRENT.scope(p, fut).await
}

fn current(f: impl FnOnce(&mut State)) {
    let _ = CURRENT.try_with(|p| p.with(f));
}

/// The task has `n` items (lessons).
pub fn set_total(n: u32) {
    current(|s| s.items_total = n);
}

/// `n` items are finished.
pub fn set_done(n: u32) {
    current(|s| s.items_done = n);
}

/// The next request writes `count` items: the JSON objects opened at `depth` (see `items_seen`).
pub fn set_request(count: u32, depth: u32) {
    current(|s| {
        s.items_request = count;
        s.item_depth = Some(depth);
    });
}

/// Name the current step (None: writing the items); `expected` output tokens of that step.
pub fn set_label(label: Option<&'static str>, expected: Option<u64>) {
    current(|s| {
        match (s.label, label) {
            (None, Some(_)) => s.label_since = Some(Instant::now()),
            (Some(_), None) => {
                if let Some(t) = s.label_since.take() {
                    s.step_secs_done += t.elapsed().as_secs_f64();
                    s.step_items += s.items_total.max(1);
                }
            }
            _ => {}
        }
        s.label = label;
        if expected.is_some() {
            s.expected_tokens = expected;
        }
    });
}

/// The labelled step is at `at` of `total` (0, 0: not counted).
pub fn set_step(at: u32, total: u32) {
    current(|s| s.step = (at, total));
}

/// Expected output tokens of a task without items.
pub fn expect_tokens(n: u64) {
    current(|s| s.expected_tokens = Some(n));
}

/// A request to the model starts (a retry starts the item count of the request again).
pub fn request_start() {
    current(|s| {
        s.request_started = Some(Instant::now());
        s.first_token = None;
        s.tokens = 0;
        s.items_seen = 0;
        s.scan = Scan::default();
    });
}

/// A streamed piece of the answer (`tokens` pieces of text).
pub fn on_text(piece: &str, tokens: u64) {
    current(|s| {
        let now = Instant::now();
        if s.first_token.is_none() {
            s.first_token = Some(now);
            let read = s.request_started.map(|r| (now - r).as_secs_f64());
            if s.label.is_some() {
                s.step_reading = read;
            } else {
                s.reading_secs = read;
            }
        }
        s.tokens += tokens;
        if let Some(d) = s.item_depth {
            s.items_seen += s.scan.feed(piece, d);
        }
    });
}

/// The request finished (its tokens and writing time count towards the speed).
pub fn request_end() {
    current(|s| {
        if let Some(f) = s.first_token.take() {
            s.writing_secs_done += f.elapsed().as_secs_f64();
        }
        s.tokens_done += s.tokens;
        if s.label.is_some() {
            s.step_tokens_done += s.tokens;
        }
        s.tokens = 0;
        s.request_started = None;
    });
}

/// Snapshot of the task this code runs in (tests).
pub fn current_snapshot() -> Option<Snapshot> {
    CURRENT.try_with(|p| snapshot(p)).ok()
}

mod estimate;
mod scan;
pub use estimate::{Prior, Snapshot, measured, seed, snapshot};
use scan::Scan;

#[cfg(test)]
mod tests;

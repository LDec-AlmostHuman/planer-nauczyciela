//! Estimates of a running task: speed, tokens per lesson, time left (2026-11-10). Figures of earlier
//! tasks of the same kind (`Prior`) stand in until this task has its own.

use super::{Progress, State, current};
use serde::Serialize;

/// Measured figures of a task, carried to the next task of the same kind.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Prior {
    /// Output tokens per item (lesson).
    pub tokens_per_item: Option<f64>,
    /// Writing speed, tokens per second.
    pub rate: Option<f64>,
    /// Reading seconds per request.
    pub reading_secs: Option<f64>,
    /// Seconds of the labelled steps (the requirements map) per item.
    pub map_secs_per_item: Option<f64>,
}

/// What the progress endpoint shows.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Snapshot {
    /// `reading` (the model reads the task) or `writing`.
    pub phase: &'static str,
    /// Seconds since the task started.
    pub elapsed_secs: u64,
    /// Output tokens so far (all requests of the task).
    pub tokens: u64,
    /// The current step besides writing the items (e.g. `requirements`).
    pub label: Option<&'static str>,
    /// Seconds in the current phase (reading this request, or writing it).
    pub phase_secs: u64,
    /// Writing speed, tokens per second.
    pub tokens_per_sec: Option<f64>,
    /// Items of the task (0 = not counted in items).
    pub items_total: u32,
    /// The item being written now (1-based; 0 while reading).
    pub item_current: u32,
    /// Estimated seconds per item including reading (for the portal's queue estimate).
    pub secs_per_item: Option<f64>,
    /// Estimated seconds left for this task.
    pub eta_secs: Option<u64>,
    /// The labelled step's count: e.g. matching the requirements of lesson `step_current` of
    /// `step_total` (both 0 when the step is not counted).
    pub step_current: u32,
    /// See `step_current`.
    pub step_total: u32,
}

/// Seed the task with what earlier tasks of its kind measured.
pub fn seed(prior: Prior) {
    current(|s| s.prior = prior);
}

/// What this task measured (for the next task of its kind); `None` where it has no figure yet.
pub fn measured(p: &Progress) -> Prior {
    p.with(|s| own(s).0)
}

/// This task's own figures, and the writing seconds so far.
fn own(s: &State) -> (Prior, f64) {
    let writing_now = s.first_token.map_or(0.0, |f| f.elapsed().as_secs_f64());
    let secs = s.writing_secs_done + writing_now;
    let tokens = s.tokens_done + s.tokens;
    // Enough writing to trust the speed; per item from finished items, or the current answer
    // with the item being written counted as half done.
    let rate = (secs > 20.0 && tokens > 0).then(|| tokens as f64 / secs);
    let seen = f64::from(s.items_seen.min(s.items_request));
    // The current answer once it has two items; before that, the finished parts (a new part
    // must not fall back to "estimating" - rehearsal 2026-11-10).
    let item_tokens = s.tokens_done - s.step_tokens_done;
    let tokens_per_item = if seen >= 2.0 {
        Some((item_tokens + s.tokens) as f64 / (f64::from(s.items_done) + seen - 0.5))
    } else if s.items_done > 0 {
        Some(item_tokens as f64 / f64::from(s.items_done))
    } else {
        None
    };
    (
        Prior {
            tokens_per_item,
            rate,
            reading_secs: s.reading_secs,
            map_secs_per_item: (s.step_items > 0)
                .then(|| s.step_secs_done / f64::from(s.step_items)),
        },
        secs,
    )
}

/// Snapshot for the progress endpoint.
pub fn snapshot(p: &Progress) -> Snapshot {
    p.with(|s| {
        let (mine, _) = own(s);
        let rate = mine.rate.or(s.prior.rate);
        let tpi = mine.tokens_per_item.or(s.prior.tokens_per_item);
        let reading = mine.reading_secs.or(s.prior.reading_secs).unwrap_or(0.0);
        let map = mine
            .map_secs_per_item
            .or(s.prior.map_secs_per_item)
            .unwrap_or(0.0);
        // This task's map still to come (it runs once, after the items).
        let map_left = if s.step_items == 0 {
            map * f64::from(s.items_total)
        } else {
            0.0
        };
        let tokens = s.tokens_done + s.tokens;
        let writing = s.first_token.is_some();
        let phase_secs = match (s.first_token, s.request_started) {
            (Some(f), _) => f.elapsed().as_secs(),
            (None, Some(r)) => r.elapsed().as_secs(),
            _ => 0,
        };
        let per_request = f64::from(s.items_request.max(1));
        let secs_per_item = match (rate, tpi) {
            (Some(r), Some(t)) => Some(t / r + reading / per_request),
            _ => None,
        };
        let eta = if s.items_total > 0 && s.label.is_none() {
            secs_per_item.map(|spi| {
                let begun = if writing {
                    s.items_seen.min(s.items_request)
                } else {
                    0
                };
                let left = f64::from(s.items_total.saturating_sub(s.items_done + begun));
                if writing {
                    // The item being written is about half done (its reading is behind it).
                    let half = if begun > 0 {
                        0.5 * (spi - reading / per_request)
                    } else {
                        0.0
                    };
                    left * spi + half.max(0.0) + map_left
                } else {
                    // Part of this request's reading is already done.
                    left * spi - (phase_secs as f64).min(reading) + map_left
                }
            })
        } else {
            // A step of known length: its tokens left, plus the rest of its reading.
            let reading = s.step_reading.unwrap_or(reading);
            // The rest of the current request's reading (between requests, the next one's reading
            // is among `requests_left`).
            let reading_left = if writing || s.request_started.is_none() {
                0.0
            } else {
                (reading - phase_secs as f64).max(0.0)
            };
            // A counted step (the requirements map: many short requests with a cached prefix) also
            // reads the new end of each request still to come.
            let requests_left = f64::from(s.step.1.saturating_sub(s.step.0));
            match (rate, s.expected_tokens) {
                (Some(r), Some(e)) => Some(
                    e.saturating_sub(s.tokens) as f64 / r + reading_left + requests_left * reading,
                ),
                _ => None,
            }
        };
        Snapshot {
            phase: if writing { "writing" } else { "reading" },
            label: s.label,
            elapsed_secs: p.started.elapsed().as_secs(),
            phase_secs,
            tokens,
            tokens_per_sec: rate.map(|r| (r * 10.0).round() / 10.0),
            items_total: s.items_total,
            item_current: if writing {
                (s.items_done + s.items_seen.max(1)).min(s.items_total)
            } else {
                0
            },
            // For the queued lessons: writing, reading and their share of the map.
            secs_per_item: secs_per_item.map(|x| (x + map).round()),
            eta_secs: eta.map(|x| x.max(0.0).round() as u64),
            step_current: s.step.0,
            step_total: s.step.1,
        }
    })
}

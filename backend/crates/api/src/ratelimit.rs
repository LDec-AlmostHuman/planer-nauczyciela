//! Small in-memory fixed-window rate limiter (per key string). Good enough for one portal
//! process; resets on restart.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Limiter: at most `max` hits per `window` for each key.
#[derive(Debug)]
pub struct RateLimiter {
    max: u32,
    window: Duration,
    hits: Mutex<HashMap<String, (Instant, u32)>>,
}

impl RateLimiter {
    /// New limiter.
    pub fn new(max: u32, window: Duration) -> Self {
        Self {
            max,
            window,
            hits: Mutex::new(HashMap::new()),
        }
    }

    /// Record a hit; returns false when the key is over the limit.
    pub fn allow(&self, key: &str) -> bool {
        let now = Instant::now();
        let Ok(mut map) = self.hits.lock() else {
            return true;
        };
        if map.len() > 10_000 {
            map.retain(|_, (start, _)| now.duration_since(*start) < self.window);
        }
        let entry = map.entry(key.to_string()).or_insert((now, 0));
        if now.duration_since(entry.0) >= self.window {
            *entry = (now, 0);
        }
        entry.1 += 1;
        entry.1 <= self.max
    }

    /// The key is over the limit in its current window (looks only; records no hit). Phase 23:
    /// an IP out of wrong class codes is refused before the lookup, so a right code cannot be
    /// told from a wrong one while it guesses.
    pub fn blocked(&self, key: &str) -> bool {
        let Ok(map) = self.hits.lock() else {
            return false;
        };
        map.get(key).is_some_and(|(start, n)| {
            Instant::now().duration_since(*start) < self.window && *n >= self.max
        })
    }

    /// Forget a key (e.g. after a successful login).
    pub fn reset(&self, key: &str) {
        if let Ok(mut map) = self.hits.lock() {
            map.remove(key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_limit_blocks_after_max_and_reset_clears() {
        let l = RateLimiter::new(2, Duration::from_secs(60));
        assert!(l.allow("a") && l.allow("a"));
        assert!(!l.allow("a"));
        assert!(l.allow("b"));
        l.reset("a");
        assert!(l.allow("a"));
    }

    #[test]
    fn test_blocked_looks_without_counting() {
        let l = RateLimiter::new(2, Duration::from_secs(60));
        assert!(!l.blocked("a"));
        assert!(l.allow("a"));
        assert!(!l.blocked("a") && !l.blocked("a"), "a look is not a hit");
        assert!(l.allow("a"));
        assert!(l.blocked("a"));
        assert!(!l.blocked("b"));
    }
}

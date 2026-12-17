//! Old test databases are dropped (2026-11-11, user: "We should only keep our latest db sets of
//! data, so not the same duplicated few times"). Every test creates its own database and none was
//! ever dropped: 1,698 of them (15 GB) had piled up on the dev Postgres and kept its background
//! work at about 28 % CPU. The names now carry their creation time (`t_<unix seconds>_<uuid>`),
//! and the first test of each test binary drops the test databases older than `KEEP`. So the
//! latest run stays for a look at a failure, nothing piles up, and a run in progress is never
//! touched (dropping each database at the end of its test would add about 0.1 s per test).

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use uuid::Uuid;

/// How long a test database is kept.
pub const KEEP: Duration = Duration::from_secs(30 * 60);

/// Set by the first test of the binary that cleans up.
static DONE: AtomicBool = AtomicBool::new(false);

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// A new test database's name: creation time and a random id.
pub fn name() -> String {
    format!("t_{}_{}", now_secs(), Uuid::new_v4().simple())
}

/// Whether a database is a test database old enough to drop: a time-stamped one older than
/// `KEEP`, or one from before the names carried a time (`t_<uuid>`). Anything else is kept.
pub fn stale(datname: &str, now: u64) -> bool {
    let hex = |s: &str| s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit());
    let Some(rest) = datname.strip_prefix("t_") else {
        return false;
    };
    match rest.split_once('_') {
        Some((secs, id)) if hex(id) => secs
            .parse::<u64>()
            .is_ok_and(|t| now.saturating_sub(t) > KEEP.as_secs()),
        Some(_) => false,
        None => hex(rest),
    }
}

/// Drop the stale test databases - once per test binary, errors ignored (another binary may be
/// dropping the same one).
pub async fn drop_old(admin: &db::Db) {
    if DONE.swap(true, Ordering::SeqCst) {
        return;
    }
    let names: Vec<String> =
        sqlx::query_scalar("SELECT datname FROM pg_database WHERE datname LIKE 't\\_%'")
            .fetch_all(admin)
            .await
            .unwrap_or_default();
    let now = now_secs();
    for n in names.into_iter().filter(|n| stale(n, now)) {
        let _ = sqlx::query(&format!("DROP DATABASE IF EXISTS {n} WITH (FORCE)"))
            .execute(admin)
            .await;
    }
}

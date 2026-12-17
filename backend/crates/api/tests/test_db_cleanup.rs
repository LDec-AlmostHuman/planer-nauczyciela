//! 2026-11-11: only the latest test databases are kept (see `common::cleanup`). Which names count
//! as stale: time-stamped test databases older than `KEEP`, and the old untimed ones; never the
//! portal's own databases or a test database of a run in progress.

mod common;

use common::cleanup::{KEEP, name, stale};

const ID: &str = "0123456789abcdef0123456789abcdef";

#[test]
fn test_only_old_test_databases_are_stale() {
    let now = 2_000_000_000;
    let keep = KEEP.as_secs();
    assert!(
        stale(&format!("t_{}_{ID}", now - keep - 1), now),
        "older than KEEP"
    );
    assert!(
        !stale(&format!("t_{}_{ID}", now - keep + 60), now),
        "a run in progress"
    );
    assert!(!stale(&format!("t_{now}_{ID}"), now));
    assert!(
        stale(&format!("t_{ID}"), now),
        "untimed, from before 2026-11-11"
    );
    for kept in [
        "portal",
        "postgres",
        "template0",
        "t_",
        "t_abc",
        "t_x_y",
        "test_1",
    ] {
        assert!(!stale(kept, now), "{kept}");
    }
}

#[test]
fn test_a_new_name_is_timed_and_not_stale() {
    let n = name();
    let (secs, id) = n.strip_prefix("t_").unwrap().split_once('_').unwrap();
    assert_eq!(id.len(), 32);
    let t: u64 = secs.parse().unwrap();
    assert!(!stale(&n, t));
    assert!(stale(&n, t + KEEP.as_secs() + 1));
}

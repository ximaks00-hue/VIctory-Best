//! Line-to-line counter deltas from kelvaroq patch `0064-monitor`.
//!
//! Credit: kelvaroq. That patch also publishes a shared-memory frame
//! monitor. This tree does not. What is ported is the accounting the frame
//! lines need once a second reader samples the same counters: report the
//! increase since the previous line, and leave the total in place, so the
//! two readers do not race a reset.
//!
//! The play path is unchanged. [`log_count`] still takes the counter with
//! `swap(0)` unless [`enabled`] is set.

use std::sync::LazyLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Opt-in, and on for a diagnostics build. Unset on a normal build keeps
/// the old take. `VICTORY_STATS_SHM=0` forces the take even then; any other
/// value of that variable forces the delta.
pub(crate) fn enabled() -> bool {
    static ON: LazyLock<bool> = LazyLock::new(|| {
        std::env::var_os("VICTORY_STATS_SHM").map_or(cfg!(feature = "diagnostics"), |v| v != "0")
    });
    *ON
}

/// The count since the last line that asked.
///
/// Off: `source.swap(0)`, as the frame lines did before this port. On: the
/// total stays, and the caller gets the increase since its own `last`.
pub(crate) fn log_count(source: &AtomicU64, last: &AtomicU64) -> u64 {
    interval(source, last, enabled())
}

fn interval(source: &AtomicU64, last: &AtomicU64, keep: bool) -> u64 {
    if !keep {
        return source.swap(0, Relaxed);
    }
    let n = source.load(Relaxed);
    n.saturating_sub(last.fetch_max(n, Relaxed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_taken_counter_is_reset() {
        let source = AtomicU64::new(5);
        let last = AtomicU64::new(99);
        assert_eq!(interval(&source, &last, false), 5);
        assert_eq!(source.load(Relaxed), 0);
        assert_eq!(last.load(Relaxed), 99);
    }

    #[test]
    fn a_kept_total_reports_the_line_to_line_delta() {
        let source = AtomicU64::new(0);
        let last = AtomicU64::new(0);
        source.fetch_add(8, Relaxed);
        assert_eq!(interval(&source, &last, true), 8);
        assert_eq!(source.load(Relaxed), 8);
        source.fetch_add(3, Relaxed);
        assert_eq!(interval(&source, &last, true), 3);
        assert_eq!(source.load(Relaxed), 11);
        assert_eq!(interval(&source, &last, true), 0);
    }
}

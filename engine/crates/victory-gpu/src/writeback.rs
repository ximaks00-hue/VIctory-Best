//! Ownership of guest bytes while GPU buffer writes are in flight. A fence may
//! complete after the title has unmapped those bytes and reused their address.
//!
//! `VICTORY_WRITEBACK=1` (default off) records remaps and filters guest stores
//! on sync `copy_back_with`, relay `relay_merge`, and card `card_merge` /
//! `card_merge_relay`. `blocked_by` stalls `Refresh` / `GpuWrite` only when
//! `needs_new_snapshot` says an unpublished remap overlaps an in-flight shader
//! write. With the flag unset those paths keep today's full-span plant and do
//! not stall a refresh on ordinary buffer overlap. `VICTORY_BACK_OWN_VIEW` is
//! skipped for those stores while the flag is on (an own view would still
//! overwrite a remapped page).
//!
//! Credit: DexNom/VIctory (`crates/victory-gpu/src/writeback.rs`).

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// Whether production writeback filtering is on (`VICTORY_WRITEBACK=1`).
pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("VICTORY_WRITEBACK").is_ok_and(|v| v.trim() == "1"))
}

static STARTED: AtomicU64 = AtomicU64::new(0);
static PUBLISHED: AtomicU64 = AtomicU64::new(0);
static LAST_CHANGE: AtomicU64 = AtomicU64::new(0);

pub(crate) fn starting(number: u64) {
    if !on() {
        return;
    }
    STARTED.store(number, Ordering::Release);
}

pub(crate) fn published(number: u64) {
    if !on() {
        return;
    }
    PUBLISHED.fetch_max(number, Ordering::Release);
}

pub(crate) fn changed_since(number: u64) -> bool {
    on() && LAST_CHANGE.load(Ordering::Acquire) >= number
}

/// Same ordered-range overlap test as DexNom `host::touches`, inlined so this
/// module does not need a `pub(crate)` on Best's private `touches`.
fn ranges_touch(ranges: &[(usize, usize)], from: usize, to: usize) -> bool {
    if from >= to {
        return false;
    }
    let at = ranges.partition_point(|r| r.1 <= from);
    ranges.get(at).is_some_and(|r| r.0 < to)
}

#[derive(Default)]
struct Changes {
    intervals: BTreeMap<usize, (usize, u64)>,
    retired: u64,
}

impl Changes {
    fn split(&mut self, at: usize) {
        if let Some((&from, &(to, stamp))) = self.intervals.range(..at).next_back()
            && at < to
        {
            self.intervals.insert(from, (at, stamp));
            self.intervals.insert(at, (to, stamp));
        }
    }

    fn record(&mut self, range: Range<usize>, started: u64, finished: u64) {
        if finished > self.retired {
            self.intervals.retain(|_, (_, stamp)| *stamp > finished);
            self.retired = finished;
        }
        if started <= finished || range.is_empty() {
            return;
        }
        self.split(range.start);
        self.split(range.end);
        let replaced: Vec<_> = self
            .intervals
            .range(range.clone())
            .map(|(&at, _)| at)
            .collect();
        for at in replaced {
            self.intervals.remove(&at);
        }
        self.intervals.insert(range.start, (range.end, started));
    }

    fn intersects_pending(
        &self,
        from: usize,
        to: usize,
        busy: &[(usize, usize)],
        finished: u64,
    ) -> bool {
        if from >= to || busy.is_empty() {
            return false;
        }
        let start = self
            .intervals
            .range(..=from)
            .next_back()
            .map_or(from, |(&at, _)| at);
        self.intervals
            .range(start..to)
            .any(|(&a, &(b, since))| since > finished && ranges_touch(busy, a.max(from), b.min(to)))
    }
}

static CHANGED: Mutex<Changes> = Mutex::new(Changes {
    intervals: BTreeMap::new(),
    retired: 0,
});

pub(crate) fn remapped(range: Range<usize>) {
    if !on() {
        return;
    }
    let mut changes = CHANGED.lock().unwrap_or_else(|e| e.into_inner());
    let started = STARTED.load(Ordering::Acquire);
    let finished = PUBLISHED.load(Ordering::Acquire);
    changes.record(range, started, finished);
    if started > finished {
        LAST_CHANGE.store(started, Ordering::Release);
    }
}

/// True when an unpublished remap overlaps both `[from, to)` and an in-flight
/// shader write in `busy`. False when writeback is off, so a refresh is not
/// stalled on ordinary buffer overlap.
pub(crate) fn needs_new_snapshot(from: usize, to: usize, busy: &[(usize, usize)]) -> bool {
    if !on() {
        return false;
    }
    let finished = PUBLISHED.load(Ordering::Acquire);
    if from >= to || LAST_CHANGE.load(Ordering::Acquire) <= finished {
        return false;
    }
    let changes = CHANGED.lock().unwrap_or_else(|e| e.into_inner());
    changes.intersects_pending(from, to, busy, finished)
}

type LaterWriters = BTreeMap<u64, Vec<(u64, Range<usize>)>>;

#[derive(Clone)]
pub(crate) struct Owners {
    first: u64,
    later: Option<Arc<LaterWriters>>,
}

impl Owners {
    pub(crate) fn single(first: u64) -> Self {
        Self { first, later: None }
    }

    pub(crate) fn declare(&mut self, number: u64, shadow: u64, ranges: &[(usize, usize)]) {
        if number > self.first {
            let writers = Arc::make_mut(self.later.get_or_insert_with(Arc::default))
                .entry(shadow)
                .or_default();
            writers.extend(ranges.iter().map(|&(from, to)| (number, from..to)));
        }
    }

    fn current(
        &self,
        changes: &Changes,
        shadow: u64,
        range: Range<usize>,
    ) -> Option<Vec<Range<usize>>> {
        let mut cursor = range.start;
        let mut parts = Vec::new();
        let search = changes
            .intervals
            .range(..=range.start)
            .next_back()
            .map_or(range.start, |(&at, _)| at);
        for (&base, &(end, since)) in changes.intervals.range(search..range.end) {
            if since < self.first || end <= range.start {
                continue;
            }
            let from = base.max(range.start);
            let to = end.min(range.end);
            if cursor < from {
                parts.push(cursor..from);
            }
            if let Some(writers) = self.later.as_ref().and_then(|m| m.get(&shadow)) {
                parts.extend(writers.iter().filter_map(|(number, wrote)| {
                    let kept = from.max(wrote.start)..to.min(wrote.end);
                    (*number > since && !kept.is_empty()).then_some(kept)
                }));
            }
            cursor = to;
        }
        if cursor == range.start {
            return None;
        }
        if cursor < range.end {
            parts.push(cursor..range.end);
        }
        parts.sort_unstable_by_key(|r| r.start);
        let mut joined: Vec<Range<usize>> = Vec::new();
        for part in parts {
            if let Some(last) = joined.last_mut()
                && part.start <= last.end
            {
                last.end = last.end.max(part.end);
            } else {
                joined.push(part);
            }
        }
        Some(joined)
    }

    /// Store surviving bytes only. Pins the guest span for the check+store.
    pub(crate) fn publish(&self, shadow: u64, address: usize, data: &[u8]) -> usize {
        if data.is_empty() {
            return 0;
        }
        let Some(end) = address.checked_add(data.len()) else {
            return 0;
        };
        let range = address..end;
        let _mapped = crate::watch::title_memory_reading_range(range.clone());
        let parts = self.current(
            &CHANGED.lock().unwrap_or_else(|e| e.into_inner()),
            shadow,
            range.clone(),
        );
        let write = |span: Range<usize>| {
            let n = span.len();
            crate::watch::writing(span.start, n);
            crate::host::write_mapped(
                span.start as *mut u8,
                data[span.start - address..].as_ptr(),
                n,
            );
            n
        };
        let Some(parts) = parts else {
            return write(range);
        };
        let bytes = parts.into_iter().map(write).sum();
        #[cfg(feature = "diagnostics")]
        if bytes < data.len() {
            static SPANS: AtomicU64 = AtomicU64::new(0);
            static BYTES: AtomicU64 = AtomicU64::new(0);
            let skipped = (data.len() - bytes) as u64;
            let total = BYTES.fetch_add(skipped, Ordering::Relaxed) + skipped;
            let count = SPANS.fetch_add(1, Ordering::Relaxed) + 1;
            if count <= 16 || count.is_power_of_two() {
                tracing::info!(
                    "stale shader buffer writeback {count}: first submission {}, shadow {shadow}, guest {address:#x}..{end:#x}, {skipped} of {} merged bytes withheld after physical remap ({total} total)",
                    self.first,
                    data.len()
                );
            }
        }
        bytes
    }
}

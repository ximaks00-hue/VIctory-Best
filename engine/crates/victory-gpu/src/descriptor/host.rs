//! Host descriptor heaps behind the title's shader-visible heaps (decision
//! 0007, step 3). Translated shaders index the heaps directly at the
//! title's descriptor positions, so each host heap keeps the title heap's
//! order: slot `i` is made from what the title wrote at slot `i`, when it
//! writes it (view creation and descriptor copies) and again when a draw
//! reads it through a table and finds the slot changed.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;

use super::{VIEW_TAG, View, view_at};
use crate::host::host;

/// The locks [`HostHeap::kept`] is spread over: slot `i` is behind lock
/// `i % KEPT_PIECES`, at place `i / KEPT_PIECES`. Neighbouring slots are
/// behind different locks on purpose: the recording threads take their
/// tables' dynamic slots from one ring, next to one another.
const KEPT_PIECES: u32 = 64;

/// Each host heap's identity, handed out in order: a range of dynamic slots
/// is given back to the heap that took it, and a heap made later at the same
/// address is not that heap ([`HostHeap::release`]).
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Whether the recording threads are spared the heap's two busiest locks
/// (`VICTORY_HEAP_LOCKS=1`; after fork pull request #1146, part 1; OFF
/// unless set until a run of ours has carried it).
///
/// Run 298's profile: the recording threads wait 49.6 ms a mean frame on
/// contended locks, about three fifths of it in [`HostHeap::mirror`] and a
/// fifth in [`HostHeap::keep`]. With the switch: a slot already made from
/// the record its draw names is found in [`HostHeap::made_now`] without
/// the slots' lock (the same answer the lock gives: nothing is done for
/// such a slot under it either), and `keep` holds only its slot's own
/// piece of `kept`, and lets the old resource go after giving it back.
/// Without it: every `mirror` takes the slots' lock, and every `keep`
/// stands in one line (`kept_one`) across the letting go, as before.
///
/// `alt`: twenty seconds with, twenty without, in turn, each change said
/// in the log.
fn heap_locks() -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    /// 0 off, 1 on, 2 in turn.
    static MODE: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    match *MODE.get_or_init(|| match std::env::var("VICTORY_HEAP_LOCKS").as_deref() {
        Ok("1") => 1,
        Ok("alt") => 2,
        _ => 0,
    }) {
        0 => false,
        1 => true,
        _ => {
            static EPOCH: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
            let on = (EPOCH.get_or_init(std::time::Instant::now).elapsed().as_secs() / 20) % 2 == 1;
            static LAST: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(2);
            if LAST.swap(u8::from(on), Relaxed) != u8::from(on) {
                tracing::info!(
                    "the host heap's slots are found made without their lock, and kept without the one line, from now (VICTORY_HEAP_LOCKS=alt): {}",
                    if on { "ON" } else { "off, both locks as usual" }
                );
            }
            on
        }
    }
}

/// Packed bitset of taken dynamic descriptor slots (16 KiB for 131,072 slots,
/// fits in L1 cache and skips 64 occupied slots per cycle).
///
/// From XaviFortes/VIctory-RDNA `13e1f5e` (GPL-3.0-or-later). Replaces the
/// per-slot `Vec<bool>` scan. Heap identity on release stays Best's.
struct DynamicBits {
    words: Vec<u64>,
    len: usize,
}

impl DynamicBits {
    fn new(len: usize) -> Self {
        Self { words: vec![0; len.div_ceil(64)], len }
    }

    /// Whether slot `index` is taken. `None`: past the bitset.
    #[cfg(test)]
    fn taken(&self, index: usize) -> Option<bool> {
        if index >= self.len {
            return None;
        }
        let word = self.words.get(index / 64)?;
        Some(word & (1u64 << (index % 64)) != 0)
    }

    /// Index of the first set bit in `[start, end)`, or `None` if all are 0.
    fn first_taken(&self, start: usize, end: usize) -> Option<usize> {
        let mut at = start;
        while at < end {
            let w = at / 64;
            let b = at % 64;
            let bits = (end - at).min(64 - b);
            let mask = if bits == 64 { !0u64 } else { ((1u64 << bits) - 1) << b };
            let hit = self.words[w] & mask;
            if hit != 0 {
                return Some(w * 64 + hit.trailing_zeros() as usize);
            }
            at += bits;
        }
        None
    }

    fn find_in(&self, start: usize, limit: usize, n: usize) -> Option<usize> {
        let mut at = start;
        while at + n <= limit {
            let w = at / 64;
            let b = at % 64;
            let shifted = self.words[w] >> b;
            let ones = shifted.trailing_ones() as usize;
            if ones > 0 {
                at += ones.min(64 - b);
                continue;
            }
            match self.first_taken(at, at + n) {
                None => return Some(at),
                Some(hit) => at = hit + 1,
            }
        }
        None
    }

    fn find_run(&self, cursor: usize, n: usize) -> Option<usize> {
        if n == 0 || n > self.len {
            return None;
        }
        if cursor + n <= self.len && self.first_taken(cursor, cursor + n).is_none() {
            return Some(cursor);
        }
        if let Some(at) = self.find_in(cursor, self.len, n) {
            return Some(at);
        }
        let second_end = cursor.saturating_add(n.saturating_sub(1)).min(self.len);
        self.find_in(0, second_end, n)
    }

    fn set_taken(&mut self, first: usize, n: usize) {
        let end = (first + n).min(self.len);
        let mut at = first;
        while at < end {
            let w = at / 64;
            let b = at % 64;
            let bits = (end - at).min(64 - b);
            let mask = if bits == 64 { !0u64 } else { ((1u64 << bits) - 1) << b };
            self.words[w] |= mask;
            at += bits;
        }
    }

    fn clear_taken(&mut self, first: usize, n: usize) -> u32 {
        let end = (first + n).min(self.len);
        let mut at = first;
        let mut freed = 0u32;
        while at < end {
            let w = at / 64;
            let b = at % 64;
            let bits = (end - at).min(64 - b);
            let mask = if bits == 64 { !0u64 } else { ((1u64 << bits) - 1) << b };
            let prev = self.words[w];
            freed += (prev & mask).count_ones();
            self.words[w] = prev & !mask;
            at += bits;
        }
        freed
    }
}

pub(crate) struct HostHeap {
    pub(crate) heap: ID3D12DescriptorHeap,
    cpu: usize,
    step: u32,
    /// Slots mirroring the title's; view heaps have `dynamic` more.
    count: u32,
    /// Dynamic slots past `count`: [`DYNAMIC`] in view heaps, none in
    /// sampler heaps. (Upstream falls back to 2^16 on a capped host heap;
    /// ours keeps 2^18 there: 2^16 and 2^17 both ran out in this title.)
    dynamic: u32,
    sampler: bool,
    /// The record (view index and generation) each slot was last made from.
    made: Mutex<Vec<u64>>,
    /// The same, readable without the lock ([`heap_locks`]): written under
    /// the lock wherever `made` is, to 0 before a slot is made again and
    /// to its record only once the slot is made and kept.
    made_now: Vec<std::sync::atomic::AtomicU64>,
    /// A fingerprint of the record each slot held when the pass over
    /// records copied in as bytes last looked at it
    /// ([`HostHeap::mirror_copied`]; 0: never looked at). Made on first use.
    copied: Mutex<Vec<u64>>,
    /// The host resource each slot views, held while the slot does: shaders
    /// index heaps directly, so a slot the title has not rewritten since it
    /// released the resource may still be read, and a freed host resource
    /// read there is a GPU page fault (the console reads stale memory).
    /// In [`KEPT_PIECES`] pieces, each behind its own lock.
    kept: Vec<Mutex<Vec<Option<ID3D12Resource>>>>,
    /// Without [`heap_locks`]: the one line every `keep` stands in, as
    /// when `kept` was behind one lock.
    kept_one: Mutex<()>,
    /// Where the search for free dynamic slots starts, and which are taken
    /// (by lists not yet reset).
    next: Mutex<(u32, DynamicBits)>,
    /// How many dynamic slots are free (changed under `next`'s lock): with
    /// fewer than a table needs, the search is not made. Once the world
    /// had taken them all, every later table of the frame searched every
    /// slot before it was refused.
    free: std::sync::atomic::AtomicU32,
    /// The shortest table that found no run of free slots since slots were
    /// last given back (changed under `next`'s lock; `u32::MAX`: none).
    /// Until something is given back the free runs only shrink, so a table
    /// of that length or longer is refused without the search. Enough
    /// slots were free, but in pieces, and every such table walked the
    /// whole ring before it was refused: 0.33 ms each with 131,072 slots,
    /// 1.0 s of the recording threads in a frame that refused 3,143 (run
    /// 45), under the lock all of them need. (A free run that lies across
    /// the place the search starts from is seen by neither.)
    too_long: std::sync::atomic::AtomicU32,
    /// View heaps: the bytes per element of the buffer view at each title
    /// slot, for shaders that pick a buffer by an index they compute
    /// (`victory_shader::emit::SLOT_STRIDES`): an upload buffer of
    /// `SLOT_STRIDES_COUNT` dwords, its GPU address and its mapping.
    strides: Option<(ID3D12Resource, u64, usize)>,
    /// View heaps: the title address of the buffer view at each title slot,
    /// four dwords per slot (address low, address high, byte length, stride),
    /// for shaders that read a descriptor's address out of a table at an
    /// index they compute (`victory_shader::emit::SLOT_VIEWS`).
    ///
    /// From uiliannn/VItoriaBr (`b62bbc0`, `5603b45`), GPL-3.0-or-later.
    views: Option<(ID3D12Resource, u64, usize)>,
    /// Title slots holding buffer views. Such a view gets its host slot
    /// (and its memory a host copy) only when something reads it: a draw
    /// through a table, or [`HostHeap::buffer_slots`] for shaders that pick
    /// buffers from the whole heap.
    buffers: Mutex<std::collections::BTreeSet<u32>>,
    /// Of those and of the slots that left the set: the ones written since
    /// [`HostHeap::buffer_changes`] last took them.
    changed: Mutex<std::collections::HashSet<u32>>,
    /// Title slots holding a view of a texture the title may fill itself (a
    /// placed texture, a texture object), with the frame from which they
    /// are due: such a texture is uploaded when a draw reads it through a
    /// table; one a shader picks by a computed index is brought up to date
    /// from here ([`HostHeap::texture_slots_due`]).
    textures: Mutex<TextureQueue>,
    /// Per title slot, the frame (plus one; 0: never) in which a draw last
    /// read it through a table, or made a table it lies in (with
    /// [`TABLED_READ`] set if the draw read it). The draw that
    /// reads such a slot brings its texture up to date itself and the slot
    /// then leaves `textures`; a write of a slot that was a table's within
    /// the last [`TABLED_FRAMES`] frames is due only [`TABLED_GRACE`]
    /// frames later, by when its draw has read it. A title that builds a
    /// table per draw writes thousands of texture views a frame into slots
    /// only tables read (the title: some 2,500 a frame in its
    /// opening cutscene, a few hundred textures over and over), and every
    /// one of them stood in the queue of textures picked by index, ahead
    /// of or behind the ones shaders do pick by index.
    tabled: Vec<std::sync::atomic::AtomicU32>,
    /// (Neptune) Per title slot: when its view was made stale while it showed a texture
    /// (tenths of a second, plus one; 0: it was not, or it has been made again since), and
    /// the slots so marked in the order they were, with that time and the view's key
    /// ([`HostHeap::stale_kept`]).
    stale_at: Vec<std::sync::atomic::AtomicU32>,
    stale_line: Mutex<std::collections::VecDeque<(u32, u32, u64)>>,
    /// The title memory each placed texture view of this heap describes,
    /// by slot and by address ([`Spans`]): which slots a newer view of
    /// other memory there makes stale, and which to look at again when the
    /// runtime maps, unmaps or writes memory ([`remapped`]).
    placed: std::sync::Arc<Mutex<Spans>>,
    /// `VICTORY_SYNC_SKIP=1` ([`sync_skip`]): what the pass over records
    /// copied in as bytes keeps of this heap's pages and slots from one
    /// pass to the next ([`SkipState`]). Empty until it first looks at a
    /// page of this heap; only placed shader-visible heaps the pass syncs
    /// ever have pages kept.
    skip: Mutex<SkipState>,
    /// Slots whose fingerprint [`HostHeap::forget_copied`] cleared since
    /// the pass last looked (and whether more than [`FORGOTTEN_MAX`] were,
    /// which drops every page kept): their pages are walked again. Noted
    /// only once the pass keeps pages of this heap (`skip_live`).
    forgotten: Mutex<(Vec<u32>, bool)>,
    /// Whether [`HostHeap::skip_begin`] ran for this heap.
    skip_live: std::sync::atomic::AtomicBool,
    /// [`NEXT_ID`]'s number for this heap ([`HostHeap::release`]).
    id: u64,
}

/// Diagnostics, since the last line (`crate::draw::tables_line`): the host
/// heap's locks as the recording threads and the others meet them.
/// 0, 1: calls of [`HostHeap::mirror`] not for a draw, for a draw; 2, 3: of
/// them, the calls that found the slot's record changed or gone; 4, 5:
/// takes of `made` that found it held, and the nanoseconds they waited
/// (every such wait is timed; a take that finds the lock free reads no
/// clock); 6, 7: of one call in 16 of each thread, the nanoseconds `made`
/// was held where the slot was as it was, where it had changed; 8, 9: the
/// calls so timed; 10: calls of `keep`; 11, 12: takes of `kept` that found
/// it held and their nanoseconds; 13, 14: the same for `next`
/// ([`HostHeap::dynamic`]).
#[cfg(feature = "diagnostics")]
pub(crate) static LOCKS: [std::sync::atomic::AtomicU64; 15] = [const { std::sync::atomic::AtomicU64::new(0) }; 15];

/// Diagnostics, since the last line (`crate::draw::tables_line`): why
/// [`HostHeap::dynamic`] refused a table. 0: fewer slots were free than it
/// asked (the ring is full: nothing to search); 1: enough were free but a
/// search for a table no longer had failed since the last release, so none
/// was made (`too_long`); 2: a search found no run of free slots that long
/// (the free slots lie apart). 3: tables that got a run lying across the
/// place the search starts from, which the search missed before it went on
/// past that place.
#[cfg(feature = "diagnostics")]
pub(crate) static DYNAMIC_WHY: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];

/// Diagnostics: the fewest free dynamic slots [`HostHeap::dynamic`] saw
/// since the last line (`u32::MAX`: it was not called).
#[cfg(feature = "diagnostics")]
pub(crate) static DYNAMIC_LOW: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(u32::MAX);

/// Takes `lock`. Diagnostics builds count a take that finds it held in
/// [`LOCKS`]`[at]` and add the nanoseconds it then waits to `[at + 1]`.
#[cfg(feature = "diagnostics")]
fn locked<T>(lock: &Mutex<T>, at: usize) -> std::sync::MutexGuard<'_, T> {
    use std::sync::atomic::Ordering::Relaxed;
    match lock.try_lock() {
        Ok(guard) => guard,
        Err(std::sync::TryLockError::Poisoned(e)) => e.into_inner(),
        Err(std::sync::TryLockError::WouldBlock) => {
            let started = std::time::Instant::now();
            let guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            LOCKS[at].fetch_add(1, Relaxed);
            LOCKS[at + 1].fetch_add(started.elapsed().as_nanos() as u64, Relaxed);
            guard
        }
    }
}

#[cfg(not(feature = "diagnostics"))]
fn locked<T>(lock: &Mutex<T>, _: usize) -> std::sync::MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(feature = "diagnostics")]
thread_local! {
    /// This thread's calls of [`HostHeap::mirror`], for timing one in 16.
    static MIRRORS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Diagnostics: one call of [`HostHeap::mirror`] while it holds `made`
/// ([`LOCKS`] 0 to 3 and 6 to 9). Declared after the lock's guard, so it
/// is dropped before the lock is given back.
#[cfg(feature = "diagnostics")]
struct Held {
    for_draw: bool,
    started: Option<std::time::Instant>,
    changed: std::cell::Cell<bool>,
}

#[cfg(feature = "diagnostics")]
impl Held {
    fn start(for_draw: bool) -> Held {
        LOCKS[usize::from(for_draw)].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let timed = MIRRORS.with(|n| {
            n.set(n.get().wrapping_add(1));
            n.get().is_multiple_of(16)
        });
        Held {
            for_draw,
            started: timed.then(std::time::Instant::now),
            changed: std::cell::Cell::new(false),
        }
    }

    /// The slot's record was not the one the slot was made from.
    fn slot_changed(&self) {
        if !self.changed.replace(true) {
            LOCKS[2 + usize::from(self.for_draw)].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    }
}

#[cfg(feature = "diagnostics")]
impl Drop for Held {
    fn drop(&mut self) {
        if let Some(started) = self.started {
            use std::sync::atomic::Ordering::Relaxed;
            let at = usize::from(self.changed.get());
            LOCKS[6 + at].fetch_add(started.elapsed().as_nanos() as u64, Relaxed);
            LOCKS[8 + at].fetch_add(1, Relaxed);
        }
    }
}

/// The spans of every view heap made ([`HostHeap::placed`]), for the
/// texture code, which has no heap at hand ([`next_start`],
/// [`first_viewed`]).
static PLACED_SPANS: Mutex<Vec<std::sync::Weak<Mutex<Spans>>>> = Mutex::new(Vec::new());

/// Where the next texture placed inside `[start, end)` starts, past the
/// first bytes of the one at `start` ([`HEAD`]): what is there of the
/// texture at `start` ends there, whatever its full size. `None`: no view
/// in a slot shaders pick by index describes memory in that range.
pub(crate) fn next_start(start: u64, end: u64) -> Option<u64> {
    let heaps = PLACED_SPANS.lock().unwrap_or_else(|e| e.into_inner());
    heaps
        .iter()
        .filter_map(std::sync::Weak::upgrade)
        .filter_map(|spans| spans.lock().unwrap_or_else(|e| e.into_inner()).next_start(start, end))
        .min()
}

/// The lowest level that a view of the placed texture at `start` shows,
/// over the slots shaders pick by index that hold one now. The title
/// views a texture from the first level it holds. `None`: no such slot.
pub(crate) fn first_viewed(start: u64) -> Option<u32> {
    let heaps = PLACED_SPANS.lock().unwrap_or_else(|e| e.into_inner());
    heaps
        .iter()
        .filter_map(std::sync::Weak::upgrade)
        .filter_map(|spans| spans.lock().unwrap_or_else(|e| e.into_inner()).first_viewed(start))
        .min()
}

/// Levels on demand (`crate::tiles`): where the placed textures start
/// whose first level with memory changed since a texture pass last took
/// them ([`HostHeap::texture_views_remade`]).
static RESHOWN: Mutex<Vec<u64>> = Mutex::new(Vec::new());

/// Since the start, of [`HostHeap::texture_views_remade`]: view slots made
/// again, those of them made while a submission was in flight, and passes
/// put off because one was (`VICTORY_VIEWS_REMADE_QUIET=1`).
static VIEWS_REMADE: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];

/// [`VIEWS_REMADE`]'s first two counts (slots made again; those made again
/// under a flight), for the seconds a device removal's report says.
pub(crate) fn views_remade() -> [u64; 2] {
    [0, 1].map(|i| VIEWS_REMADE[i].load(std::sync::atomic::Ordering::Relaxed))
}

enum Applied {
    Shown,
    Already,
    Dropped,
}

/// A slot waiting to show the texture at `handle` until submission `after`
/// has finished. `after == u64::MAX` is a heap-worker publish not stamped
/// with its submission yet ([`stamp_show_wave`]).
///
/// avatarmanz/VIctory-7900XTX, and the same queue in codec-d/cool_fox.
/// This tree has no `texture::ahead` job: the list path records `after`
/// from [`HostList::defer_host`], and the worker path is stamped when the
/// submission that runs the upload list begins.
struct Flip {
    after: u64,
    heap: usize,
    index: u32,
    handle: u64,
    key: u64,
    /// [`begin_show_wave`] on the thread that queued a worker publish.
    wave: u64,
    /// Frame the slot was asked in (`crate::frame::current`).
    since: u64,
}

/// Whether a title slot shows a texture that is new to it only once the
/// submission with its upload has finished (`VICTORY_SHOW_AFTER=1`; off
/// unless that variable is set and is not `0`).
///
/// Shown at once, lists already on the card read the slot by index while
/// the texture is still being made. The 7900XTX stand-in (and cool_fox,
/// which carries the same queue) holds a 1x1 neutral texture until the
/// upload submission finishes. Here that hold sits on the texture pass's
/// list mirror and on [`HostHeap::publish`], not on every [`HostHeap::mirror`].
pub(crate) fn show_after() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_SHOW_AFTER").is_some_and(|v| v != "0"))
}

static FLIPS: Mutex<Vec<Flip>> = Mutex::new(Vec::new());

/// A show-after hold still sitting in an open command list, so a synchronous
/// decoration bake can copy that texture itself (`VICTORY_BAKE_UPLOAD=1`).
/// Recorded only while that switch is on. Off, [`HostHeap::texture_slot_show_after`]
/// pushes straight to [`FLIPS`] at submit time, as before.
pub(crate) struct PendingListFlip {
    id: u64,
    origin: usize,
    flip: Flip,
}

impl PendingListFlip {
    pub(crate) fn origin(&self) -> usize {
        self.origin
    }

    pub(crate) fn index(&self) -> u32 {
        self.flip.index
    }

    pub(crate) fn handle(&self) -> u64 {
        self.flip.handle
    }

    pub(crate) fn key(&self) -> u64 {
        self.flip.key
    }
}

static NEXT_PENDING_FLIP: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
static PENDING_LIST_FLIPS: Mutex<Vec<PendingListFlip>> = Mutex::new(Vec::new());
static PENDING_LIST_COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn take_pending_list_flip(id: u64) -> Option<Flip> {
    if PENDING_LIST_COUNT.load(std::sync::atomic::Ordering::Acquire) == 0 {
        return None;
    }
    let mut pending = PENDING_LIST_FLIPS.lock().unwrap_or_else(|e| e.into_inner());
    let pos = pending.iter().position(|p| p.id == id)?;
    let entry = pending.swap_remove(pos);
    PENDING_LIST_COUNT.store(pending.len(), std::sync::atomic::Ordering::Release);
    Some(entry.flip)
}

fn remove_pending_list_flip(id: u64) {
    let _ = take_pending_list_flip(id);
}

/// While `VICTORY_BAKE_UPLOAD=1`, remember the hold until the list is
/// submitted so a bake can promote it. The submit still pushes [`FLIPS`]
/// unless the bake took the entry.
fn defer_tracked_show_after(
    list: &crate::host::HostList,
    heap: usize,
    index: u32,
    handle: u64,
    key: u64,
) {
    use std::sync::atomic::Ordering::{Relaxed, Release};
    let id = NEXT_PENDING_FLIP.fetch_add(1, Relaxed);
    {
        let mut pending = PENDING_LIST_FLIPS.lock().unwrap_or_else(|e| e.into_inner());
        pending.push(PendingListFlip {
            id,
            origin: std::ptr::from_ref(list) as usize,
            flip: Flip {
                after: 0,
                heap,
                index,
                handle,
                key,
                wave: 0,
                since: crate::frame::current(),
            },
        });
        PENDING_LIST_COUNT.store(pending.len(), Release);
    }
    struct PendingGuard(u64);
    impl PendingGuard {
        fn id(&self) -> u64 {
            self.0
        }
    }
    impl Drop for PendingGuard {
        fn drop(&mut self) {
            remove_pending_list_flip(self.0);
        }
    }
    let guard = PendingGuard(id);
    list.defer_host(move || {
        // `guard.id()` moves `guard` into this closure (Rust 2021 would
        // otherwise copy the field and drop the guard before submit).
        let Some(flip) = take_pending_list_flip(guard.id()) else {
            return;
        };
        let after = crate::host::submissions().0;
        push_flip(flip.heap, flip.index, flip.handle, flip.key, after, 0);
    });
}

thread_local! {
    /// Wave of heap-worker publishes this thread has not stamped yet.
    static SHOW_WAVE: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Starts a wave of heap-worker publishes. The submitting thread calls
/// this before [`crate::heap_worker::take_ready`] and
/// [`stamp_show_wave`] after `STARTED` advances, so those publishes wait
/// for that submission and not for another thread's.
pub(crate) fn begin_show_wave() {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let wave = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    SHOW_WAVE.with(|wave_id| wave_id.set(wave));
}

/// Worker publishes queued on this thread with [`begin_show_wave`] wait
/// for `submission` (the one about to run their upload lists).
pub(crate) fn stamp_show_wave(submission: u64) {
    if !show_after() {
        return;
    }
    let wave = SHOW_WAVE.with(|wave_id| wave_id.get());
    if wave == 0 {
        return;
    }
    let mut flips = FLIPS.lock().unwrap_or_else(|e| e.into_inner());
    for flip in flips.iter_mut() {
        if flip.after == u64::MAX && flip.wave == wave {
            flip.after = submission;
        }
    }
}

/// Slots shown after their upload, the frames they waited, the longest
/// wait, how many were given the neutral texture, and how many were not
/// shown any more when their submission finished.
static LATE: [std::sync::atomic::AtomicU64; 5] = [const { std::sync::atomic::AtomicU64::new(0) }; 5];

/// Slots made from their new view after the upload submission finished,
/// and those the title had written again by then.
pub(crate) static FLIPPED: [std::sync::atomic::AtomicU64; 2] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 2];

fn record_key(handle: u64) -> u64 {
    // Title memory may be unmapped; `title_view_words` probes via the kernel.
    match super::title_view_words(handle) {
        Some([tag, i, generation]) if tag == VIEW_TAG => {
            u64::from(generation) << 32 | u64::from(i)
        }
        _ => 0,
    }
}

fn push_flip(heap: usize, index: u32, handle: u64, key: u64, after: u64, wave: u64) {
    let mut flips = FLIPS.lock().unwrap_or_else(|e| e.into_inner());
    flips.retain(|flip| !(flip.heap == heap && flip.index == index));
    flips.push(Flip {
        after,
        heap,
        index,
        handle,
        key,
        wave,
        since: crate::frame::current(),
    });
}

/// A 1x1 gray texture, in the place of one whose upload has not finished.
fn neutral() -> Option<&'static ID3D12Resource> {
    static TEXTURE: std::sync::OnceLock<Option<ID3D12Resource>> = std::sync::OnceLock::new();
    TEXTURE
        .get_or_init(|| {
            use windows::core::Interface;
            let host = host()?;
            let device = &host.device;
            let (from, data) = host.upload_buffer(256)?;
            // SAFETY: the upload buffer's mapping, then a private copy
            // queue waited on before the texture is sampled. Not
            // [`Host::execute`]: the first hold can run on the texture
            // pass, which must not re-enter submission.
            unsafe {
                std::ptr::write_bytes(data, 0x80, 256);
                let mut made: Option<ID3D12Resource> = None;
                device
                    .CreateCommittedResource(
                        &D3D12_HEAP_PROPERTIES {
                            Type: D3D12_HEAP_TYPE_DEFAULT,
                            ..Default::default()
                        },
                        D3D12_HEAP_FLAG_NONE,
                        &D3D12_RESOURCE_DESC {
                            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                            Width: 1,
                            Height: 1,
                            DepthOrArraySize: 1,
                            MipLevels: 1,
                            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                            ..Default::default()
                        },
                        D3D12_RESOURCE_STATE_COMMON,
                        None,
                        &mut made,
                    )
                    .ok()?;
                let made = made?;
                let queue: ID3D12CommandQueue = device
                    .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
                        Type: D3D12_COMMAND_LIST_TYPE_COPY,
                        ..Default::default()
                    })
                    .ok()?;
                let allocator: ID3D12CommandAllocator =
                    device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_COPY).ok()?;
                let list: ID3D12GraphicsCommandList = device
                    .CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_COPY, &allocator, None)
                    .ok()?;
                let to = D3D12_TEXTURE_COPY_LOCATION {
                    pResource: std::mem::transmute_copy(&made),
                    Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                    Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
                };
                let footprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                    Offset: 0,
                    Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                        Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                        Width: 1,
                        Height: 1,
                        Depth: 1,
                        RowPitch: 256,
                    },
                };
                let source = D3D12_TEXTURE_COPY_LOCATION {
                    pResource: std::mem::transmute_copy(&from),
                    Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                    Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: footprint },
                };
                list.CopyTextureRegion(&to, 0, 0, 0, &source, None);
                list.Close().ok()?;
                let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).ok()?;
                let command: ID3D12CommandList = list.cast().ok()?;
                queue.ExecuteCommandLists(&[Some(command)]);
                queue.Signal(&fence, 1).ok()?;
                fence
                    .SetEventOnCompletion(1, windows::Win32::Foundation::HANDLE::default())
                    .ok()?;
                Some(made)
            }
        })
        .as_ref()
}

/// Makes the descriptor of [`neutral`] for a 2D or 2D-array slot of
/// `view`. Other kinds get a null view of their own kind.
fn neutral_for(view: &View, at: D3D12_CPU_DESCRIPTOR_HANDLE, texture: &ID3D12Resource) -> Option<ID3D12Resource> {
    const TEXTURE2D: u32 = 4;
    const TEXTURE2D_ARRAY: u32 = 5;
    let dimension = match view {
        View::Shader(_, Some(desc)) => desc[1],
        View::Placed(false, resource, desc) if resource[0] != 1 => desc[1],
        _ => 0,
    };
    let desc = match dimension {
        TEXTURE2D => D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() },
            },
        },
        TEXTURE2D_ARRAY => D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2DARRAY,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                Texture2DArray: D3D12_TEX2D_ARRAY_SRV {
                    MipLevels: 1,
                    ArraySize: 1,
                    ..Default::default()
                },
            },
        },
        _ => {
            null_for(view, at);
            return None;
        }
    };
    let Some(host) = host() else {
        null_for(view, at);
        return None;
    };
    // SAFETY: a slot of our heap and the live neutral texture.
    unsafe { host.device.CreateShaderResourceView(texture, Some(&desc), at) };
    Some(texture.clone())
}

/// Whether view slots of textures with levels on demand are made again
/// only while no submission is in flight (`VICTORY_VIEWS_REMADE_QUIET=1`;
/// off by default: at every texture pass, as before). A texture then
/// shows its new level a pass or more later. After fork pull request
/// #1219, whose author lost the device with slots rewritten under lists
/// already sent; whether that is behind the losses here is not known.
fn views_remade_quiet() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_VIEWS_REMADE_QUIET").is_some_and(|v| v == "1"))
}

/// The first level with memory of the placed texture at `start` changed:
/// its slots are made again at the next texture pass.
pub(crate) fn levels_changed(start: u64) {
    RESHOWN.lock().unwrap_or_else(|e| e.into_inner()).push(start);
}

/// Levels on demand (`crate::tiles`): where the placed textures start
/// whose last upload left a held level without tiles (the card had no
/// room, or no heap could be had), and when (`crate::host::moment`). A
/// texture pass makes their slots due again once the card has room
/// ([`HostHeap::texture_slots_waiting`]).
static WAITING: Mutex<std::collections::BTreeMap<u64, u64>> = Mutex::new(std::collections::BTreeMap::new());

/// The last upload of the placed texture at `start` left a held level
/// without tiles. A texture picked by index is uploaded once and then
/// only when its memory is found changed, and its staging buffer goes
/// with the upload: without this the level stayed empty (the texture
/// blurred, or black if no level had tiles) for as long as the title left
/// its memory alone, where a texture refused for want of room is tried
/// again.
pub(crate) fn levels_waiting(start: u64) {
    WAITING.lock().unwrap_or_else(|e| e.into_inner()).insert(start, crate::host::moment());
}

/// Title memory by the placed texture views that describe it: per span of
/// memory (its start, its end at full size) the title slots holding a
/// view of a texture that takes exactly that span. A console title need
/// not clear a descriptor when it streams a texture out, so a newer view
/// that cannot be there together with an older one is all that says the
/// older one is stale ([`Rule`] says when that is). Views of one span with
/// different descriptions (the formats of one family, say) are one
/// texture's.
///
/// Spans may overlap: a texture's smallest levels lie at the start of its
/// memory, and a title that holds only those puts the next texture where
/// the larger ones would be (the title: three 512x256 textures
/// of 0x2c000 bytes each whose starts are 0x2000 and 0x4000 apart, all
/// three read by the same frame's draws, run 188). What is there of a
/// texture ends where the next one starts.
/// No host heap is needed, so it is tested without one.
#[derive(Default)]
pub(crate) struct Spans {
    /// When a newer view makes an older one stale.
    rule: Rule,
    by_start: std::collections::BTreeMap<u64, (u64, std::collections::BTreeSet<u32>)>,
    by_slot: std::collections::HashMap<u32, u64>,
    /// The level each slot's view starts at ([`Spans::shows`]).
    first: std::collections::HashMap<u32, u32>,
    /// The bytes a placed texture takes, by resource description: worked
    /// out once for each (a title writes the views of a few thousand
    /// descriptions, thousands of times a frame).
    sizes: std::collections::HashMap<[u32; 14], Option<u64>>,
}

/// When a view the title writes makes an older view of other memory stale.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Rule {
    /// When it starts where the older one starts: at the same address
    /// with another length, or within the older one's first [`HEAD`]
    /// bytes (or the older within its own). No two textures share the
    /// block of their smallest levels. A view that only reaches into the
    /// address range of an older texture's larger levels says nothing.
    #[default]
    Start,
    /// Whenever their spans at full size overlap (the rule until run
    /// 188, where it made null the slots of textures packed as above:
    /// each view written took its neighbours out of the queue and off the
    /// card, for good). `VICTORY_STALE_TEXTURES=overlap`.
    Overlap,
    /// Never; a view that would be stale under [`Rule::Overlap`] is left
    /// out of the spans instead. `VICTORY_STALE_TEXTURES=0`, as before.
    Never,
}

/// The first bytes of a placed texture that are its own under
/// [`Rule::Start`]: the 4 KiB block its smallest levels share. (Of 129
/// pairs of overlapping neighbours in the listings of runs 188 and 189,
/// none starts closer than 0x2000 to the one before it.)
const HEAD: u64 = 4096;

impl Spans {
    /// The bytes of title memory a placed texture with the resource
    /// description `desc` takes (`crate::resource::placed_bytes`).
    fn bytes(&mut self, desc: &[u32; 14]) -> Option<u64> {
        if let Some(&known) = self.sizes.get(desc) {
            return known;
        }
        let bytes = crate::resource::placed_bytes(desc);
        self.sizes.insert(*desc, bytes);
        bytes
    }

    /// The starts of the spans that overlap `[start, end)`, each taken to
    /// end where the next one starts: the last span that starts before
    /// `start`, if it reaches past it at full size, and every span that
    /// starts inside.
    fn overlapping(&self, start: u64, end: u64) -> Vec<u64> {
        let before = self
            .by_start
            .range(..start)
            .next_back()
            .filter(|(_, span)| span.0 > start)
            .map(|(at, _)| *at);
        before.into_iter().chain(self.by_start.range(start..end).map(|(at, _)| *at)).collect()
    }

    /// Slot `index` holds a view of a texture in `[start, end)`. `newer`:
    /// the title wrote it now, so the slots whose views cannot be there
    /// with it ([`Rule`]) are stale: they are returned, and forgotten.
    /// Otherwise (a draw made the slot from what it held), and under
    /// [`Rule::Never`], a view that clashes with other spans is left out.
    fn note(&mut self, index: u32, start: u64, end: u64, newer: bool) -> Vec<u32> {
        let same = |span: Option<&(u64, std::collections::BTreeSet<u32>)>| span.is_some_and(|s| s.0 == end);
        if self.by_slot.get(&index) == Some(&start) && same(self.by_start.get(&start)) {
            return Vec::new();
        }
        self.forget(index);
        if end <= start {
            return Vec::new();
        }
        let rule = self.rule;
        // The spans the view cannot be there with.
        let clashing: Vec<u64> = match rule {
            Rule::Start => self
                .by_start
                .range(start.saturating_sub(HEAD - 1)..start.saturating_add(HEAD))
                .map(|(at, _)| *at)
                .collect(),
            Rule::Overlap | Rule::Never => self.overlapping(start, end),
        };
        let mut stale = Vec::new();
        for at in clashing {
            if at == start && same(self.by_start.get(&at)) {
                continue;
            }
            if !newer || rule == Rule::Never {
                return stale;
            }
            if let Some((old_end, slots)) = self.by_start.remove(&at) {
                // The first of them are said with both spans, to tell a
                // replacement from a neighbour in one launch's log.
                static SAID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
                if SAID.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 48 {
                    tracing::info!(
                        slot = index,
                        start = format_args!("{start:#x}"),
                        end = format_args!("{end:#x}"),
                        stale_start = format_args!("{at:#x}"),
                        stale_end = format_args!("{old_end:#x}"),
                        stale_slots = slots.len(),
                        rule = ?rule,
                        "a placed texture view makes older views of other memory stale"
                    );
                }
                for slot in slots {
                    self.by_slot.remove(&slot);
                    stale.push(slot);
                }
            }
        }
        self.by_start.entry(start).or_insert_with(|| (end, Default::default())).1.insert(index);
        self.by_slot.insert(index, start);
        stale
    }

    /// The view in slot `index` starts at level `first` of its texture.
    fn shows(&mut self, index: u32, first: u32) {
        self.first.insert(index, first);
    }

    /// The lowest level a view of the texture at `start` starts at.
    fn first_viewed(&self, start: u64) -> Option<u32> {
        self.by_start.get(&start)?.1.iter().filter_map(|slot| self.first.get(slot)).min().copied()
    }

    /// The first span that starts inside `[start, end)` past the first
    /// [`HEAD`] bytes of it.
    fn next_start(&self, start: u64, end: u64) -> Option<u64> {
        self.by_start.range(start.saturating_add(HEAD)..end).next().map(|(at, _)| *at)
    }

    /// The slots that hold a view of the texture at `start`.
    fn slots_at(&self, start: u64) -> Vec<u32> {
        self.by_start.get(&start).map(|span| span.1.iter().copied().collect()).unwrap_or_default()
    }

    /// Slot `index` holds no placed texture view any more.
    fn forget(&mut self, index: u32) {
        self.first.remove(&index);
        let Some(start) = self.by_slot.remove(&index) else {
            return;
        };
        if let Some(span) = self.by_start.get_mut(&start) {
            span.1.remove(&index);
            if span.1.is_empty() {
                self.by_start.remove(&start);
            }
        }
    }

    /// The slots whose texture's memory overlaps `[start, end)`.
    fn slots_in(&self, start: u64, end: u64) -> Vec<u32> {
        self.overlapping(start, end)
            .iter()
            .filter_map(|at| self.by_start.get(at))
            .flat_map(|span| span.1.iter().copied())
            .collect()
    }

    /// The slots of the textures that hold bytes of `[start, end)`, for a
    /// write there: as [`Spans::slots_in`], but when a texture starts at
    /// `start` itself the one before it is left out (it ends where that
    /// one starts, and a request that fills a texture begins at its first
    /// byte: `slots_in` would name its neighbour with every such write).
    fn slots_holding(&self, start: u64, end: u64) -> Vec<u32> {
        if end <= start {
            return Vec::new();
        }
        let before = if self.by_start.contains_key(&start) {
            None
        } else {
            self.by_start.range(..start).next_back().filter(|(_, span)| span.0 > start).map(|(_, span)| span)
        };
        before
            .into_iter()
            .chain(self.by_start.range(start..end).map(|(_, span)| span))
            .flat_map(|span| span.1.iter().copied())
            .collect()
    }
}

/// Title memory written behind the guards' back whose bytes are there
/// (DirectStorage's reads into physical pages, at the addresses the title
/// has them mapped; `crate::watch::title_memory_written`), since a texture
/// pass last took the ranges ([`page_written`]). Kept apart from
/// [`REMAPPED`] so that what such writes do is counted by itself.
static PAGE_WRITTEN: Mutex<Vec<(u64, u64)>> = Mutex::new(Vec::new());

/// Since the start: such ranges kept for a pass; ranges dropped because no
/// pass took them; slots of placed textures that held bytes of them when a
/// pass took them; of those, the slots whose texture had been uploaded
/// before the write (out of the queue, or in it after an upload): they are
/// the ones that kept the bytes from before, and the ones made due when
/// `VICTORY_PAGE_WRITES` asks for it.
pub(crate) static PAGE_WRITES: [std::sync::atomic::AtomicU64; 4] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 4];

/// Frames from the pass that takes a written range to the look at its
/// slots: the levels of one texture arrive in a few requests, and a look
/// two frames on takes those of the next frame with it.
const PAGE_WRITE_AFTER: u64 = 2;

/// The bytes of a write the guards do not see are in title memory `[at,
/// at + len)`: the placed textures there changed with no descriptor
/// written and nothing mapped. Kept for the next texture pass
/// ([`HostHeap::texture_slots_page_written`]), as [`remapped`] keeps its
/// ranges; locks one mutex and calls nothing.
pub(crate) fn page_written(at: usize, len: usize) {
    use std::sync::atomic::Ordering::Relaxed;
    /// Ranges kept until a pass takes them.
    const MOST: usize = 1 << 15;
    let (start, end) = (at as u64, at.saturating_add(len) as u64);
    if end <= SPANNED[0].load(Relaxed) || start >= SPANNED[1].load(Relaxed) {
        return;
    }
    let mut ranges = PAGE_WRITTEN.lock().unwrap_or_else(|e| e.into_inner());
    PAGE_WRITES[0].fetch_add(1, Relaxed);
    if let Some(last) = ranges.last_mut()
        && last.1 == start
    {
        last.1 = end;
        return;
    }
    if ranges.len() >= MOST {
        PAGE_WRITES[1].fetch_add(ranges.len() as u64, Relaxed);
        ranges.clear();
    }
    ranges.push((start, end));
}

/// Title memory the runtime mapped, unmapped or is about to write since a
/// texture pass last took the ranges ([`remapped`]).
static REMAPPED: Mutex<Vec<(u64, u64)>> = Mutex::new(Vec::new());

/// The lowest start and the highest end of any span of [`Spans`] so far
/// (the start is `u64::MAX` until there is one): what the runtime does to
/// memory outside is none of the texture pass's business.
static SPANNED: [std::sync::atomic::AtomicU64; 2] = [
    std::sync::atomic::AtomicU64::new(u64::MAX),
    std::sync::atomic::AtomicU64::new(0),
];

/// Since the start: slots whose view a newer view of other memory there
/// made stale; ranges of memory noted as mapped, unmapped or written;
/// ranges dropped because no pass took them; slots made due by such
/// ranges; and made slots whose memory was found unmapped (made null).
pub(crate) static STALE: [std::sync::atomic::AtomicU64; 5] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 5];

/// (Neptune) Since the start: slots that went on showing their texture when their view was
/// made stale ([`HostHeap::stale_kept`]), those made null at the cap (`VICTORY_STALE_KEEP_MAX_MS`), and those
/// made again before.
pub(crate) static STALE_KEPT: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];

/// (Neptune) How long a slot made stale goes on showing its texture
/// (`VICTORY_STALE_KEEP_MS`, 10,000; 0: null at once, as before).
fn stale_keep_ms() -> u64 {
    static MS: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *MS.get_or_init(|| std::env::var("VICTORY_STALE_KEEP_MS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(10_000))
}

/// How long a kept slot may wait for its replacement view before it is made null
/// (`VICTORY_STALE_KEEP_MAX_MS`, 120,000). `VICTORY_STALE_EXPIRE_NULL=1`: null after [`stale_keep_ms`].
fn stale_expire_ms() -> u64 {
    static MS: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *MS.get_or_init(|| {
        if std::env::var_os("VICTORY_STALE_EXPIRE_NULL").is_some_and(|v| v == "1") {
            return stale_keep_ms();
        }
        std::env::var("VICTORY_STALE_KEEP_MAX_MS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(120_000)
    })
}

/// When a view the title writes makes older views of other memory stale
/// ([`Rule`]): where it starts in the block of their smallest levels, by
/// default; `VICTORY_STALE_TEXTURES=0`: never, as before;
/// `VICTORY_STALE_TEXTURES=overlap`: wherever their spans overlap, the rule
/// until run 188.
fn stale_rule() -> Rule {
    static RULE: std::sync::OnceLock<Rule> = std::sync::OnceLock::new();
    *RULE.get_or_init(|| match std::env::var("VICTORY_STALE_TEXTURES").as_deref() {
        Ok("0") => Rule::Never,
        Ok("overlap") => Rule::Overlap,
        _ => Rule::Start,
    })
}

/// The runtime mapped or unmapped title memory `[at, at + len)`, or is
/// about to write it through the kernel (`crate::watch`): the placed
/// textures there may have arrived, gone, or changed with no descriptor
/// written. The range is kept for the next texture pass
/// ([`HostHeap::texture_slots_remapped`]). Called with the runtime's own
/// locks held: this locks one mutex of its own and calls nothing.
pub(crate) fn remapped(at: usize, len: usize) {
    use std::sync::atomic::Ordering::Relaxed;
    /// Ranges kept until a pass takes them.
    const MOST: usize = 1 << 15;
    let (start, end) = (at as u64, at.saturating_add(len) as u64);
    if end <= SPANNED[0].load(Relaxed) || start >= SPANNED[1].load(Relaxed) {
        return;
    }
    let mut ranges = REMAPPED.lock().unwrap_or_else(|e| e.into_inner());
    STALE[1].fetch_add(1, Relaxed);
    // Pages are mapped one after the other.
    if let Some(last) = ranges.last_mut()
        && last.1 == start
    {
        last.1 = end;
        return;
    }
    if ranges.len() >= MOST {
        // No pass runs (no shader that picks textures by index is bound):
        // the slots there are looked at when they are due, as before.
        STALE[2].fetch_add(ranges.len() as u64, Relaxed);
        ranges.clear();
    }
    ranges.push((start, end));
}

/// Frames for which a slot a draw read through a table counts as a table's
/// slot ([`HostHeap::tabled`]).
const TABLED_FRAMES: u64 = 240;

/// Frames a write of a table's slot waits in the queue for the draw that
/// reads it, before the slot is taken for one shaders pick by index.
/// Frames as `crate::frame::current` counts them: in its opening cutscene
/// The title begins two or three of them per frame it presents
/// (435 begun in the 353 s of run 52's, for some 140 presented).
const TABLED_GRACE: u64 = 8;

/// In [`HostHeap::tabled`]: a draw read the slot in that frame.
const TABLED_READ: u32 = 1 << 31;

/// Since the start: writes of texture views into slots that count as a
/// table's (due later), and slots that left the queue because a draw read
/// them through a table.
pub(crate) static TABLED_WRITES: [std::sync::atomic::AtomicU64; 2] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 2];

/// Whether slots draws read through tables leave the queue of textures
/// picked by index; `VICTORY_TABLED_TEXTURES=1` keeps them in it as
/// before.
fn tabled_out() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_TABLED_TEXTURES").is_none_or(|v| v != "1"))
}

/// What the queue of textures picked by index knows of a title slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Waiting {
    /// The frame from which the slot is due.
    due: u64,
    /// The frame it was written in.
    written: u64,
    /// Which write of the queue put it here: the pass hands it back with
    /// what it did, so a slot written again meanwhile stays as written.
    write: u64,
    /// Looks in a row that found nothing to upload (its memory not mapped,
    /// or no more of it than at the last upload).
    looks: u8,
    /// Bytes of its memory that were mapped when it was last uploaded
    /// without all of it there; 0: not uploaded yet.
    mapped: u64,
    /// For a slot uploaded whole and looked at again
    /// ([`TextureQueue::recheck`]): where its memory is (address, bytes),
    /// the fingerprint it had at the upload, how many looks found it
    /// unchanged, and the frame of the upload. A fingerprint of 0: none.
    checked: (u64, u64, u64, u8, u64),
}

thread_local! {
    /// This thread is inside [`HostHeap::publish`].
    static PUBLISHING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The queue of title slots whose texture view waits to be brought up to
/// date for shaders that pick textures by index: which are due, and in
/// which order (no host heap needed, so it is tested without one).
#[derive(Default)]
pub(crate) struct TextureQueue {
    slots: std::collections::BTreeMap<u32, Waiting>,
    writes: u64,
    /// Slots held back because the card had no room for the host copy
    /// they need ([`TextureQueue::hold`]), each with the write it was
    /// held as.
    held: std::collections::BTreeMap<u32, u64>,
}

impl TextureQueue {
    /// A texture view was written into slot `index` in `frame`, due from
    /// frame `due`. `seen`: it was not written, a draw or the pass made
    /// the host slot from a view the queue may hold already, which then
    /// stays as it is.
    fn written(&mut self, index: u32, frame: u64, due: u64, seen: bool) {
        if seen && self.slots.contains_key(&index) {
            return;
        }
        self.writes += 1;
        let write = self.writes;
        self.slots.insert(index, Waiting { due, written: frame, write, looks: 0, mapped: 0, checked: (0, 0, 0, 0, 0) });
    }

    fn remove(&mut self, index: u32) {
        self.slots.remove(&index);
    }

    /// Up to `max` slots due at `frame`, each with its write number, in
    /// the order to serve them:
    /// - first the ones looked at before (their memory was not mapped, or
    ///   only part of it): the look is a query, and memory that has
    ///   arrived since is what the title streamed in last;
    /// - then the others, the newest write first and the oldest next, in
    ///   turns: slot order served the low slots of a backlog of
    ///   25,000-40,000 while the textures of the shot on screen waited
    ///   (run 52: 98% of the drawn pixels had no colour texture in the
    ///   first 3D frames).
    fn due(&self, frame: u64, max: usize) -> Vec<(u32, u64)> {
        let mut again: Vec<(u64, u32, u64)> = Vec::new();
        let mut fresh: Vec<(u64, u32, u64)> = Vec::new();
        for (&index, w) in self.slots.iter().filter(|(_, w)| w.due <= frame) {
            let class = if w.looks > 0 || w.mapped > 0 { &mut again } else { &mut fresh };
            class.push((w.written, index, w.write));
        }
        // By the number of the write, counted over the run.
        let newest_first = |a: &(u64, u32, u64), b: &(u64, u32, u64)| b.2.cmp(&a.2);
        again.sort_unstable_by(newest_first);
        fresh.sort_unstable_by(newest_first);
        let mut order: Vec<(u32, u64)> = again.iter().map(|&(_, index, write)| (index, write)).collect();
        let (mut new, mut old) = (0, fresh.len());
        while new < old && order.len() < max {
            order.push((fresh[new].1, fresh[new].2));
            new += 1;
            if new < old && order.len() < max {
                old -= 1;
                order.push((fresh[old].1, fresh[old].2));
            }
        }
        order.truncate(max);
        order
    }

    /// The entry of `index` if it is still the write the pass was handed.
    fn same(&mut self, index: u32, write: u64) -> Option<&mut Waiting> {
        self.slots.get_mut(&index).filter(|w| w.write == write)
    }

    /// Slot `index` is up to date: out of the queue until written again.
    fn done(&mut self, index: u32, write: u64) {
        if self.same(index, write).is_some() {
            self.slots.remove(&index);
        }
    }

    /// Nothing to upload at slot `index` now: looked at again after 1, 2,
    /// 4, ... frames, at most `most`.
    fn later(&mut self, index: u32, write: u64, frame: u64, most: u64) {
        if let Some(w) = self.same(index, write) {
            w.due = frame + (1u64 << w.looks.min(16)).min(most.max(1));
            w.looks = w.looks.saturating_add(1);
        }
    }

    /// The card has no room for the host copy slot `index` needs: it is
    /// not handed out again before frame `due`, or before the card has
    /// room again ([`TextureQueue::room`]). Nothing else of it changes: it
    /// is not a slot "waiting for its memory", and when it is due it has
    /// its old place among the slots never looked at. (It stayed due, so
    /// every pass on a full card looked at the same few hundred slots
    /// again and stopped there, and the slots behind them were never
    /// reached: the ones whose host copy exists and only wants bringing up
    /// to date, and the ones whose memory went, which is what lets host
    /// copies go and makes room.)
    fn hold(&mut self, index: u32, write: u64, due: u64) {
        if let Some(w) = self.same(index, write) {
            w.due = w.due.max(due);
            self.held.insert(index, write);
        }
    }

    /// The card has room again at `frame`: the slots held back for lack of
    /// it are due now, as if they had never been held. Returns how many.
    fn room(&mut self, frame: u64) -> usize {
        let held = std::mem::take(&mut self.held);
        let mut back = 0;
        for (index, write) in held {
            if let Some(w) = self.same(index, write) {
                w.due = w.due.min(frame);
                back += 1;
            }
        }
        back
    }

    /// Slot `index` was uploaded with `mapped` bytes of its memory there,
    /// not all of it: looked at again from frame `due`.
    fn partly(&mut self, index: u32, write: u64, due: u64, mapped: u64) {
        if let Some(w) = self.same(index, write) {
            (w.due, w.looks, w.mapped) = (due, 0, mapped.max(1));
        }
    }

    /// Slot `index` was uploaded whole from memory `at` (address, bytes)
    /// with fingerprint `print`: looked at again from frame `due`, for a
    /// title that fills a texture's memory after it wrote the view (the
    /// `looks`-th such look; `uploaded` is the upload's frame).
    #[allow(clippy::too_many_arguments)]
    fn recheck(&mut self, index: u32, write: u64, due: u64, at: (u64, u64), print: u64, looks: u8, uploaded: u64) {
        if let Some(w) = self.same(index, write) {
            (w.due, w.looks, w.mapped) = (due, 1, 0);
            w.checked = (at.0, at.1, print, looks, uploaded);
        }
    }

    /// Of the slots `indices`, the ones that wait for their upload, due or
    /// not and held or not, each with its write number as
    /// [`TextureQueue::due`] hands it out: for a pass that has to bring
    /// those very slots up to date now (`crate::draw::State::bake_sources`).
    /// Not the ones uploaded whole that wait for another look.
    fn queued(&self, indices: &[u32]) -> Vec<(u32, u64)> {
        indices
            .iter()
            .filter_map(|&index| self.slots.get(&index).filter(|w| w.checked.2 == 0).map(|w| (index, w.write)))
            .collect()
    }

    /// Puts the slots `indices` into the queue as written in `frame` and
    /// due at once, unless they wait in it for their upload already: for
    /// texture views a shader is about to pick by index whose host slot
    /// shows nothing and which nothing would bring up to date (a view the
    /// spans took for stale when the title wrote a newer one of memory it
    /// clashes with, [`Spans::note`], and which the title reads all the
    /// same). One uploaded whole that waits for another look is put back
    /// too: that look would find its memory unchanged and leave it.
    fn requeue(&mut self, indices: &[u32], frame: u64) {
        for &index in indices {
            if self.slots.get(&index).is_none_or(|w| w.checked.2 != 0) {
                self.written(index, frame, frame, false);
            }
        }
    }

    /// What [`TextureQueue::recheck`] noted of slot `index`, if it is
    /// waiting for such a look.
    fn checked(&self, index: u32) -> Option<(u64, u64, u64, u8, u64)> {
        self.slots.get(&index).map(|w| w.checked).filter(|c| c.2 != 0)
    }

    /// The memory slot `index`'s texture lies in was mapped, unmapped or
    /// written in `frame`: the slot is looked at from frame `due` as one
    /// written now, whatever was known of it (a pass at work on it does
    /// not take it out).
    fn changed(&mut self, index: u32, frame: u64, due: u64) {
        self.writes += 1;
        let write = self.writes;
        let due = self.slots.get(&index).map_or(due, |w| w.due.min(due));
        self.slots.insert(index, Waiting { due, written: frame, write, looks: 0, mapped: 0, checked: (0, 0, 0, 0, 0) });
    }

    /// Bytes of slot `index`'s memory that were mapped at its last upload
    /// (0: not uploaded, or all of it was).
    fn mapped(&self, index: u32) -> u64 {
        self.slots.get(&index).map_or(0, |w| w.mapped)
    }

    /// For the frame line: slots in the queue; of them due at `frame`;
    /// waiting for their memory (looked at, never uploaded); uploaded in
    /// part; and the frames the oldest due one has waited since its write.
    fn census(&self, frame: u64) -> [u64; 5] {
        let mut c = [self.slots.len() as u64, 0, 0, 0, 0];
        for w in self.slots.values() {
            if w.mapped > 0 {
                c[3] += 1;
            } else if w.looks > 0 {
                c[2] += 1;
            }
            if w.due <= frame {
                c[1] += 1;
                c[4] = c[4].max(frame.saturating_sub(w.written));
            }
        }
        c
    }
}

/// Whether `view` is of a texture the title may fill itself: a texture it
/// placed in memory, or a texture object.
pub(crate) fn is_texture_view(view: &View) -> bool {
    match view {
        View::Placed(false, resource, _) => resource[0] != 1,
        View::Shader(r, _) => crate::resource::buffer_bytes(*r as crate::object::This).is_none(),
        _ => false,
    }
}

/// Buffer views left null because the host would refuse them
/// ([`buffer_view_ok`]), since the start.
pub(crate) static REFUSED_VIEWS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Whether the host device is gone, and why (the first time it is asked
/// after that): for passes that make many views, to name the one that did
/// it.
pub(crate) fn device_removed() -> Option<String> {
    let host = host()?;
    // SAFETY: a plain query.
    let reason = unsafe { host.device.GetDeviceRemovedReason() };
    reason.err().map(|e| e.to_string())
}

/// Writes of title view-heap slots with a placed texture view and with a
/// view of a texture object, since the start (diagnostic counts).
/// Slots asked again by [`HostHeap::texture_slots_blank`] since the start:
/// shown with no level judged held (Z), null in no queue (N).
#[cfg(feature = "diagnostics")]
pub(crate) static REASKED: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];
pub(crate) static PLACED_TEXTURE_SLOTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub(crate) static OBJECT_TEXTURE_SLOTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Bytes per element and typed integer format bits of a buffer view, decoded
/// in a single pass over the view descriptor; `(None, 0)` if not a buffer view.
///
/// From codec-d/cool_fox (`f4b48ad`), GPL-3.0-or-later. The kind bits are
/// [`victory_shader::emit::VIEW_INTEGER`] and [`victory_shader::emit::VIEW_SIGNED`].
fn view_stride_and_kind(view: &View) -> (Option<u32>, u32) {
    use victory_shader::emit::{VIEW_INTEGER, VIEW_SIGNED};
    let Some((stride, raw, format)) = view_elements(view) else {
        return (None, 0);
    };
    let bytes = if stride > 0 {
        stride
    } else if raw {
        1
    } else {
        crate::resource::element(format).map_or(0, |(bytes, _)| bytes as u32)
    };
    let kind = if stride == 0 && !raw {
        match format {
            3 | 7 | 12 | 17 | 25 | 30 | 36 | 42 | 50 | 57 | 62 => VIEW_INTEGER,
            4 | 8 | 14 | 18 | 32 | 38 | 43 | 52 | 59 | 64 => VIEW_INTEGER | VIEW_SIGNED,
            _ => 0,
        }
    } else {
        0
    };
    (Some(bytes), kind)
}

/// Packed [`victory_shader::emit::SLOT_STRIDES`] word for `view`.
fn view_stride_word(view: &View) -> u32 {
    let (stride, kind) = view_stride_and_kind(view);
    stride.unwrap_or(0) | kind
}

#[cfg(test)]
fn view_stride(view: &View) -> Option<u32> {
    view_stride_and_kind(view).0
}

#[cfg(test)]
fn view_kind(view: &View) -> u32 {
    view_stride_and_kind(view).1
}

/// A buffer view's structure stride, whether it is raw, and its format;
/// `None` if `view` is not a buffer view.
fn view_elements(view: &View) -> Option<(u32, bool, u32)> {
    const BUFFER: u32 = 1;
    let (words, unordered): (&[u32; 10], bool) = match view {
        View::Shader(_, Some(d)) if d[1] == BUFFER => (d, false),
        View::Unordered(_, _, Some(d)) if d[1] == BUFFER => (d, true),
        View::Placed(unordered, resource, d) if resource[0] == BUFFER => {
            (d[..10].try_into().ok()?, *unordered)
        }
        _ => return None,
    };
    // SAFETY: buffer views' union members.
    Some(unsafe {
        if unordered {
            let d = uav_desc(words);
            let b = d.Anonymous.Buffer;
            (
                b.StructureByteStride,
                b.Flags.0 & D3D12_BUFFER_UAV_FLAG_RAW.0 != 0,
                d.Format.0 as u32,
            )
        } else {
            let d = srv_desc(words);
            let b = d.Anonymous.Buffer;
            (
                b.StructureByteStride,
                b.Flags.0 & D3D12_BUFFER_SRV_FLAG_RAW.0 != 0,
                d.Format.0 as u32,
            )
        }
    })
}

/// Host heaps' GPU ranges (start, bytes, bytes per slot, sampler), for
/// device-removed reports: a shader indexing a heap past its end faults.
static GPU_RANGES: Mutex<Vec<(u64, u64, u64, bool)>> = Mutex::new(Vec::new());

/// For device-removed reports: where host GPU address `va` lies against
/// the host descriptor heaps.
pub(crate) fn near_heaps(va: u64) -> String {
    let ranges = GPU_RANGES.lock().unwrap_or_else(|e| e.into_inner());
    let mut text = String::new();
    for &(start, bytes, step, sampler) in ranges.iter() {
        let kind = if sampler { "sampler" } else { "view" };
        let place = if va < start {
            format!("{:#x} below", start - va)
        } else if va < start + bytes {
            format!("inside, slot {}", (va - start) / step)
        } else {
            format!("{:#x} past its end (slot {})", va - start - bytes, (va - start) / step)
        };
        text.push_str(&format!("; {kind} heap {start:#x}+{bytes:#x}: {place}"));
    }
    text
}

/// The host's limit for shader-visible view heaps on resource binding
/// tiers 1 and 2; tier 3 hardware may take more.
const PORTABLE_VIEWS: u32 = 1_000_000;

/// The size of every host view heap on a host that takes more than
/// [`PORTABLE_VIEWS`] (AMD): the title's heap (a little over 1,000,000
/// views in the retail game) plus [`DYNAMIC`] fits with room to spare, and
/// the last slot is the null slot every view index at or past it reads.
const UNCAPPED_VIEWS: u32 = 1 << 21;

/// Picks, once, the null slot at the end of every host view heap and tells
/// the translator now (`set_view_heap_limit`) instead of when the title's
/// heap is made: a shader keeps the limit it was translated with, and the
/// title makes 25 pipelines (their shaders translated at once) before it
/// makes its view heap. Called before a shader is translated and before a
/// view heap is made.
///
/// Every host clamps. A host that caps view heaps at [`PORTABLE_VIEWS`]
/// (NVIDIA) hung on a view index past the heap; one that does not (AMD
/// RDNA3, RX 7900 XT) took a page fault and removed the device on entering
/// the world: a compute program read view slot 16,777,088 (0xffff80) of a
/// heap of 1,507,328, past its end. Unclamped, that index is undefined on
/// any host.
pub(crate) fn probe_view_limit() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let Some(host) = host() else { return };
        let fits = |count: u32| {
            // SAFETY: plain heap creation; the heap is released at once.
            let made: windows::core::Result<ID3D12DescriptorHeap> = unsafe {
                host.device
                    .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                        Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                        NumDescriptors: count,
                        Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        NodeMask: 0,
                    })
            };
            made.is_ok()
        };
        let views = if fits(UNCAPPED_VIEWS) {
            UNCAPPED_VIEWS
        } else {
            PORTABLE_VIEWS
        };
        tracing::info!(
            views,
            "host view heaps hold {views} views; view indices are clamped to the null slot at the end from the first shader on"
        );
        victory_shader::emit::set_view_heap_limit(views - 1);
    });
}

/// Slots past the title's in a view heap, for tables a draw needs made
/// afresh (constant buffers copied per draw). A list holds the slots it
/// took until it is reset (its submissions have run) or released.
/// 2^16 ran out in the world ("no free dynamic descriptor slots", run 11;
/// upstream PR #336 takes 2^18). On a host heap capped at 1,000,000 views
/// (NVIDIA) these come out of the title's slots, whose highest seen is
/// about 720,000: 2^17 left 868,000 of them, and ran out in the opening
/// cutscene (a frame asks for up to 16,000 tables while the frame before
/// still holds its own; a draw refused its table read slots never made
/// for it, and the card stopped within frames). 2^18 leaves 737,000; a
/// table past them is made afresh in these slots like any other.
pub(crate) const DYNAMIC: u32 = 1 << 18;

impl HostHeap {
    pub(crate) fn new(sampler: bool, count: u32) -> Option<Self> {
        let host = host()?;
        let kind = if sampler {
            D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER
        } else {
            D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV
        };
        let make = |count: u32| -> windows::core::Result<ID3D12DescriptorHeap> {
            // SAFETY: plain heap creation.
            unsafe {
                host.device
                    .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                        Type: kind,
                        NumDescriptors: count,
                        Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        NodeMask: 0,
                    })
            }
        };
        let extra = if sampler { 0 } else { DYNAMIC };
        // A view heap ends at the null slot shaders clamp view indices to
        // (`probe_view_limit`), whatever the title's own count: the title's
        // slots, then the dynamic ones, then null up to and with that slot.
        if !sampler {
            probe_view_limit();
        }
        let null = if sampler {
            0
        } else {
            victory_shader::emit::view_heap_limit()
        };
        let (heap, count, size) = if null == 0 {
            match make(count + extra) {
                Ok(heap) => (heap, count, count + extra),
                Err(e) => {
                    tracing::warn!(error = %e, count, sampler, "no host descriptor heap");
                    return None;
                }
            }
        } else {
            let size = null + 1;
            let fitted = if count + extra <= null {
                count
            } else {
                // shortcut: descriptors past the host's limit are left out; a title that reaches
                // them needs remapping. They read the null slot instead.
                tracing::warn!(count, "host view heap capped at {size}; views past it read a null slot");
                null - extra
            };
            match make(size) {
                Ok(heap) => (heap, fitted, size),
                Err(e) => {
                    tracing::warn!(error = %e, count, size, "no host view heap");
                    return None;
                }
            }
        };
        // SAFETY: a live heap.
        let (cpu, step) = unsafe {
            (
                heap.GetCPUDescriptorHandleForHeapStart().ptr,
                host.device.GetDescriptorHandleIncrementSize(kind),
            )
        };
        tracing::debug!(count, sampler, "host descriptor heap");
        // SAFETY: a live shader-visible heap.
        let gpu = unsafe { heap.GetGPUDescriptorHandleForHeapStart().ptr };
        GPU_RANGES.lock().unwrap_or_else(|e| e.into_inner()).push((
            gpu,
            u64::from(size) * u64::from(step),
            u64::from(step),
            sampler,
        ));
        let strides = (!sampler)
            .then(|| {
                let bytes = u64::from(victory_shader::emit::SLOT_STRIDES_COUNT) * 4;
                let (buffer, data) = host.upload_buffer(bytes)?;
                // SAFETY: the buffer's whole mapping; a live buffer.
                let gpu = unsafe {
                    std::ptr::write_bytes(data, 0, bytes as usize);
                    buffer.GetGPUVirtualAddress()
                };
                crate::host::name(&buffer, || "element strides by view heap slot".to_owned());
                Some((buffer, gpu, data as usize))
            })
            .flatten();
        let views = (!sampler)
            .then(|| {
                let bytes = u64::from(victory_shader::emit::SLOT_VIEWS_COUNT)
                    * u64::from(victory_shader::emit::SLOT_VIEW_BYTES);
                let (buffer, data) = host.upload_buffer(bytes)?;
                // SAFETY: the buffer's whole mapping; a live buffer.
                let gpu = unsafe {
                    std::ptr::write_bytes(data, 0, bytes as usize);
                    buffer.GetGPUVirtualAddress()
                };
                crate::host::name(&buffer, || "view addresses by view heap slot".to_owned());
                Some((buffer, gpu, data as usize))
            })
            .flatten();
        let h = HostHeap {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            heap,
            cpu,
            step,
            count,
            dynamic: extra,
            sampler,
            made: Mutex::new(vec![0; count as usize]),
            made_now: (0..count).map(|_| std::sync::atomic::AtomicU64::new(0)).collect(),
            copied: Mutex::new(Vec::new()),
            kept: (0..KEPT_PIECES)
                .map(|_| Mutex::new(vec![None; (count + extra).div_ceil(KEPT_PIECES) as usize]))
                .collect(),
            kept_one: Mutex::new(()),
            next: Mutex::new((0, DynamicBits::new(extra as usize))),
            free: std::sync::atomic::AtomicU32::new(DYNAMIC),
            too_long: std::sync::atomic::AtomicU32::new(u32::MAX),
            strides,
            views,
            buffers: Mutex::default(),
            changed: Mutex::default(),
            textures: Mutex::default(),
            tabled: (0..if sampler { 0 } else { count })
                .map(|_| std::sync::atomic::AtomicU32::new(0))
                .collect(),
            stale_at: (0..if sampler { 0 } else { count })
                .map(|_| std::sync::atomic::AtomicU32::new(0))
                .collect(),
            stale_line: Mutex::default(),
            placed: {
                let spans = std::sync::Arc::<Mutex<Spans>>::default();
                if !sampler {
                    PLACED_SPANS
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .push(std::sync::Arc::downgrade(&spans));
                }
                spans
            },
            skip: Mutex::default(),
            forgotten: Mutex::default(),
            skip_live: std::sync::atomic::AtomicBool::new(false),
        };
        // A slot never written is undefined: shaders reading one (a slot
        // the title wrote in a way we do not know, or a table entry no
        // used-resource entry names) read a wild address. Every slot starts
        // null instead.
        let started = std::time::Instant::now();
        if let Err(e) = h.fill_null(kind, size) {
            tracing::warn!(error = %e, "host descriptor heap not made null");
        }
        tracing::debug!(ms = started.elapsed().as_millis(), "host descriptor heap made null");
        Some(h)
    }

    /// Makes the first `total` slots null: one null slot in a CPU-side heap,
    /// doubled by copies to a block, the block copied over the heap.
    fn fill_null(&self, kind: D3D12_DESCRIPTOR_HEAP_TYPE, total: u32) -> windows::core::Result<()> {
        const BLOCK: u32 = 1 << 16;
        let Some(host) = host() else { return Ok(()) };
        // SAFETY: plain heap creation and copies inside live heaps.
        unsafe {
            let block: ID3D12DescriptorHeap =
                host.device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                    Type: kind,
                    NumDescriptors: BLOCK,
                    ..Default::default()
                })?;
            let start = block.GetCPUDescriptorHandleForHeapStart();
            let at = |i: u32| D3D12_CPU_DESCRIPTOR_HANDLE {
                ptr: start.ptr + (i * self.step) as usize,
            };
            if self.sampler {
                null_sampler(start);
            } else {
                null_view(start);
            }
            let mut filled = 1;
            while filled < BLOCK {
                let n = filled.min(BLOCK - filled);
                host.device.CopyDescriptorsSimple(n, at(filled), start, kind);
                filled += n;
            }
            let mut done = 0;
            while done < total {
                let n = BLOCK.min(total - done);
                host.device.CopyDescriptorsSimple(n, self.cpu(done), start, kind);
                done += n;
            }
        }
        Ok(())
    }

    /// A plain point sampler at slot `index`, for sampler slots without a
    /// view.
    fn null_sampler(&self, index: u32) {
        null_sampler(self.cpu(index));
    }
}

/// A plain point sampler at `at`.
fn null_sampler(at: D3D12_CPU_DESCRIPTOR_HANDLE) {
    let Some(host) = host() else { return };
    let desc = D3D12_SAMPLER_DESC {
        Filter: D3D12_FILTER_MIN_MAG_MIP_POINT,
        AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        MaxAnisotropy: 1,
        ComparisonFunc: D3D12_COMPARISON_FUNC_NEVER,
        ..Default::default()
    };
    // SAFETY: a slot of a sampler heap of ours.
    unsafe { host.device.CreateSampler(&desc, at) };
}

impl HostHeap {
    /// `n` consecutive free dynamic slots (view heaps only), taken until
    /// [`HostHeap::release`]: the first's index.
    pub(crate) fn dynamic(&self, n: u32) -> Option<u32> {
        if self.sampler || n == 0 || n > self.dynamic {
            return None;
        }
        #[cfg(feature = "diagnostics")]
        let started = std::time::Instant::now();
        #[cfg(feature = "diagnostics")]
        crate::copystat::add(crate::copystat::C::DynamicAsked, 1);
        let mut guard = locked(&self.next, 13);
        let (next, taken) = &mut *guard;
        let free = self.free.load(std::sync::atomic::Ordering::Relaxed);
        #[cfg(feature = "diagnostics")]
        DYNAMIC_LOW.fetch_min(free, std::sync::atomic::Ordering::Relaxed);
        let room = free >= n;
        let enough = room && n < self.too_long.load(std::sync::atomic::Ordering::Relaxed);
        let n = n as usize;
        // Search from `next` on, then from the start and on past `next` by
        // n - 1 slots: a free run that lies across `next` is found only
        // there (the first part sees its end, the second its start; upstream
        // c1c32819e9). Without that such a table was refused with room for
        // it, and `too_long` then refused every table as long until the
        // next release. [`DynamicBits::find_run`] is that scan.
        let cursor = *next as usize;
        let found = if enough { taken.find_run(cursor, n) } else { None };
        let Some(first) = found else {
            if enough {
                self.too_long.fetch_min(n as u32, std::sync::atomic::Ordering::Relaxed);
            }
            #[cfg(feature = "diagnostics")]
            DYNAMIC_WHY[if !room {
                0
            } else if !enough {
                1
            } else {
                2
            }]
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            static ONCE: std::sync::Once = std::sync::Once::new();
            ONCE.call_once(|| tracing::warn!(n, "no free dynamic descriptor slots: a table is not made"));
            #[cfg(feature = "diagnostics")]
            {
                use crate::copystat::{C, add};
                add(C::DynamicRefused, 1);
                add(C::DynamicNs, started.elapsed().as_nanos() as u64);
            }
            return None;
        };
        #[cfg(feature = "diagnostics")]
        crate::copystat::add(crate::copystat::C::DynamicNs, started.elapsed().as_nanos() as u64);
        // A run that starts before `next` and reaches it was found in the
        // second half of the scan (the old `step >= end` count).
        #[cfg(feature = "diagnostics")]
        if first < cursor && first + n > cursor {
            DYNAMIC_WHY[3].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        taken.set_taken(first, n);
        self.free.fetch_sub(n as u32, std::sync::atomic::Ordering::Relaxed);
        *next = ((first + n) % DYNAMIC as usize) as u32;
        Some(self.count + first as u32)
    }

    /// The title slots this heap has host slots for; fewer than the title's
    /// when the host caps its size.
    pub(crate) fn count(&self) -> u32 {
        self.count
    }

    /// This heap's identity ([`NEXT_ID`]): dynamic slots are given back only
    /// to it, never to a heap made later at the same address.
    pub(crate) fn id(&self) -> u64 {
        self.id
    }

    /// The GPU address of the table of element strides by title slot (view
    /// heaps).
    pub(crate) fn strides_gpu(&self) -> Option<u64> {
        self.strides.as_ref().map(|s| s.1)
    }

    /// The table's buffer, for a list to hold.
    pub(crate) fn strides_buffer(&self) -> Option<&ID3D12Resource> {
        self.strides.as_ref().map(|s| &s.0)
    }

    /// The GPU address of the table of view addresses by title slot.
    pub(crate) fn views_gpu(&self) -> Option<u64> {
        self.views.as_ref().map(|s| s.1)
    }

    /// The view-address table's buffer, for a list to hold.
    pub(crate) fn views_buffer(&self) -> Option<&ID3D12Resource> {
        self.views.as_ref().map(|s| &s.0)
    }

    /// Up to `max` title slots whose texture view is due at `frame`, each
    /// with its write number, in the order to serve them
    /// ([`TextureQueue::due`]), and the queue's counts
    /// ([`TextureQueue::census`]).
    pub(crate) fn texture_slots_due(&self, frame: u64, max: usize) -> (Vec<(u32, u64)>, [u64; 5]) {
        let textures = self.textures.lock().unwrap_or_else(|e| e.into_inner());
        (if max == 0 { Vec::new() } else { textures.due(frame, max) }, textures.census(frame))
    }

    /// See [`TextureQueue::requeue`].
    pub(crate) fn texture_slots_requeue(&self, indices: &[u32], frame: u64) {
        self.textures.lock().unwrap_or_else(|e| e.into_inner()).requeue(indices, frame);
    }

    /// See [`TextureQueue::queued`].
    pub(crate) fn texture_slots_queued(&self, indices: &[u32]) -> Vec<(u32, u64)> {
        self.textures.lock().unwrap_or_else(|e| e.into_inner()).queued(indices)
    }

    /// Every title slot of the queue that is due at `frame`, and whether
    /// it was uploaded before (in part, or whole and waiting for another
    /// look): for the card accounting line
    /// (`crate::resource::card_accounting`).
    pub(crate) fn texture_slots_all_due(&self, frame: u64) -> Vec<(u32, bool)> {
        let textures = self.textures.lock().unwrap_or_else(|e| e.into_inner());
        textures
            .slots
            .iter()
            .filter(|(_, w)| w.due <= frame)
            .map(|(&index, w)| (index, w.mapped > 0 || w.checked.2 != 0))
            .collect()
    }

    /// The texture view of title slot `index` (as handed out with `write`)
    /// was brought up to date: due again from frame `again` (uploaded with
    /// that many bytes of its memory there, not all), or not until the
    /// slot is written again.
    pub(crate) fn texture_slot_done(&self, index: u32, write: u64, again: Option<(u64, u64)>) {
        let mut textures = self.textures.lock().unwrap_or_else(|e| e.into_inner());
        match again {
            Some((frame, mapped)) => textures.partly(index, write, frame, mapped),
            None => textures.done(index, write),
        }
    }

    /// Title slot `index` was uploaded whole: see [`TextureQueue::recheck`].
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn texture_slot_recheck(
        &self,
        index: u32,
        write: u64,
        due: u64,
        at: (u64, u64),
        print: u64,
        looks: u8,
        uploaded: u64,
    ) {
        let mut textures = self.textures.lock().unwrap_or_else(|e| e.into_inner());
        textures.recheck(index, write, due, at, print, looks, uploaded);
    }

    /// See [`TextureQueue::checked`].
    pub(crate) fn texture_slot_checked(&self, index: u32) -> Option<(u64, u64, u64, u8, u64)> {
        self.textures.lock().unwrap_or_else(|e| e.into_inner()).checked(index)
    }

    /// Nothing to upload at title slot `index` now (its memory is not
    /// mapped, or no more of it than before): looked at again after 1, 2,
    /// 4, ... frames, at most `most`.
    pub(crate) fn texture_slot_later(&self, index: u32, write: u64, frame: u64, most: u64) {
        let mut textures = self.textures.lock().unwrap_or_else(|e| e.into_inner());
        textures.later(index, write, frame, most);
    }

    /// See [`TextureQueue::hold`].
    pub(crate) fn texture_slot_held(&self, index: u32, write: u64, due: u64) {
        self.textures.lock().unwrap_or_else(|e| e.into_inner()).hold(index, write, due);
    }

    /// See [`TextureQueue::room`].
    pub(crate) fn texture_slots_room(&self, frame: u64) -> usize {
        self.textures.lock().unwrap_or_else(|e| e.into_inner()).room(frame)
    }

    /// Bytes of title slot `index`'s memory that were mapped when it was
    /// last uploaded in part (0: not uploaded, or whole).
    pub(crate) fn texture_slot_mapped(&self, index: u32) -> u64 {
        self.textures.lock().unwrap_or_else(|e| e.into_inner()).mapped(index)
    }

    /// Takes the ranges of title memory the runtime mapped, unmapped or
    /// wrote since the last call ([`remapped`]) and makes the slots whose
    /// placed texture lies there due from the next frame (by when a write
    /// under way has landed): memory that arrived is uploaded, memory that
    /// went makes the slot null ([`HostHeap::texture_slot_gone`]), and a
    /// texture streamed into the place of another of the same description
    /// is uploaded although no descriptor says so. Slots tables read are
    /// left to their draws. Returns how many slots it made due.
    /// shortcut: the ranges are kept in one place for all heaps; the heap
    /// whose pass runs first takes them (a title has one view heap).
    pub(crate) fn texture_slots_remapped(&self, frame: u64) -> usize {
        use std::sync::atomic::Ordering::Relaxed;
        self.texture_slots_page_written(frame);
        let ranges = std::mem::take(&mut *REMAPPED.lock().unwrap_or_else(|e| e.into_inner()));
        if ranges.is_empty() {
            return 0;
        }
        let mut slots: Vec<u32> = {
            let placed = self.placed.lock().unwrap_or_else(|e| e.into_inner());
            ranges.iter().flat_map(|&(start, end)| placed.slots_in(start, end)).collect()
        };
        slots.sort_unstable();
        slots.dedup();
        slots.retain(|&slot| !self.tabled_lately(slot, frame));
        let mut textures = self.textures.lock().unwrap_or_else(|e| e.into_inner());
        for &slot in &slots {
            textures.changed(slot, frame, frame + 1);
        }
        STALE[3].fetch_add(slots.len() as u64, Relaxed);
        slots.len()
    }

    /// Takes the ranges of title memory written behind the guards' back
    /// since the last call ([`page_written`]) and finds the slots whose
    /// placed texture holds bytes of them ([`Spans::slots_holding`]). A
    /// slot whose texture was uploaded before the write shows the bytes
    /// from before: with `VICTORY_PAGE_WRITES` (`crate::watch::page_writes`,
    /// bit 2) it is due again [`PAGE_WRITE_AFTER`] frames on, as memory
    /// mapped under it would make it ([`HostHeap::texture_slots_remapped`]);
    /// its host copy exists, so the upload needs no room on the card. A
    /// slot still waiting for its first upload is left as it is: that
    /// upload takes the bytes that are there by then. Slots tables read
    /// are left to their draws. Counted either way; returns how many slots
    /// it made due.
    fn texture_slots_page_written(&self, frame: u64) -> usize {
        let ranges = std::mem::take(&mut *PAGE_WRITTEN.lock().unwrap_or_else(|e| e.into_inner()));
        if ranges.is_empty() {
            return 0;
        }
        self.slots_written_under(&ranges, frame, crate::watch::page_writes() & 2 != 0)[2]
    }

    /// [`HostHeap::texture_slots_page_written`] for `ranges` (start, end):
    /// the slots that held bytes of them, those of them uploaded before,
    /// and those made due (the latter, if `due`).
    fn slots_written_under(&self, ranges: &[(u64, u64)], frame: u64, due: bool) -> [usize; 3] {
        use std::sync::atomic::Ordering::Relaxed;
        let mut slots: Vec<u32> = {
            let placed = self.placed.lock().unwrap_or_else(|e| e.into_inner());
            ranges.iter().flat_map(|&(start, end)| placed.slots_holding(start, end)).collect()
        };
        slots.sort_unstable();
        slots.dedup();
        slots.retain(|&slot| !self.tabled_lately(slot, frame));
        let held = slots.len();
        let mut textures = self.textures.lock().unwrap_or_else(|e| e.into_inner());
        // Uploaded before: out of the queue, or in it after an upload (in
        // part, or whole and being looked at again).
        slots.retain(|slot| textures.slots.get(slot).is_none_or(|w| w.mapped > 0 || w.checked.2 != 0));
        PAGE_WRITES[2].fetch_add(held as u64, Relaxed);
        PAGE_WRITES[3].fetch_add(slots.len() as u64, Relaxed);
        if !due {
            return [held, slots.len(), 0];
        }
        for &slot in &slots {
            textures.changed(slot, frame, frame + PAGE_WRITE_AFTER);
        }
        [held, slots.len(), slots.len()]
    }

    /// Whether host slot `index` is made from the very record the title
    /// has at `handle` now. Its host texture then exists (a slot keeps what
    /// it views), so bringing that texture up to date takes no memory of
    /// the card.
    pub(crate) fn texture_slot_made_from(&self, index: u32, handle: u64) -> bool {
        if index >= self.count {
            return false;
        }
        // SAFETY: the handle is a descriptor slot in title memory.
        let [tag, i, generation] = unsafe { (handle as *const [u32; 3]).read_unaligned() };
        let key = u64::from(generation) << 32 | u64::from(i);
        if tag != VIEW_TAG {
            return false;
        }
        // And the slot holds a host resource: a slot is also noted as made
        // from a view the host could not make (`make` gave nothing, the
        // slot is null and keeps nothing). The host copy of such a
        // texture is held by no slot, may have been let go, and would be
        // made anew here, with the card full. `made` first, then `kept`,
        // as `mirror` takes them.
        let made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        made.get(index as usize).is_some_and(|&made| made != 0 && made == key)
            && self.kept[(index % KEPT_PIECES) as usize]
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get((index / KEPT_PIECES) as usize)
                .is_some_and(Option::is_some)
    }

    /// Levels on demand (`crate::tiles`): makes again the host slots of the
    /// placed textures whose first level with memory changed since the
    /// last call ([`levels_changed`]), each from the view it was made
    /// from, so that it shows the texture from that level ([`make`]). Only
    /// slots that are made; a slot draws read through a table is made by
    /// its draw. Returns how many it made.
    /// shortcut: the starts are kept in one place for all heaps; the heap
    /// whose pass runs first takes them (a title has one view heap).
    /// Levels on demand (`crate::tiles`): the card has room, so the slots
    /// of up to [`Self::WAITING_A_PASS`] placed textures whose upload left
    /// a held level without tiles at least a second ago
    /// ([`levels_waiting`]) are due again from the next frame, as memory
    /// mapped under them would make them
    /// ([`HostHeap::texture_slots_remapped`]): the upload then gives the
    /// level its tiles. To be called only while the card has room: without
    /// it the upload would give nothing again. Slots tables read are left
    /// to their draws (`texture.rs` `upload` asks again for those). Returns
    /// how many slots it made due.
    /// shortcut: kept in one place for all heaps, as the starts below.
    pub(crate) fn texture_slots_waiting(&self, frame: u64) -> usize {
        if self.sampler {
            return 0;
        }
        let starts: Vec<u64> = {
            let mut waiting = WAITING.lock().unwrap_or_else(|e| e.into_inner());
            if waiting.is_empty() {
                return 0;
            }
            let starts: Vec<u64> = waiting
                .iter()
                .filter(|&(_, &since)| crate::host::long_ago(since, 1000, 2))
                .map(|(&start, _)| start)
                .take(Self::WAITING_A_PASS)
                .collect();
            for start in &starts {
                waiting.remove(start);
            }
            starts
        };
        if starts.is_empty() {
            return 0;
        }
        let mut slots: Vec<u32> = {
            let placed = self.placed.lock().unwrap_or_else(|e| e.into_inner());
            starts.iter().flat_map(|&start| placed.slots_at(start)).collect()
        };
        slots.sort_unstable();
        slots.dedup();
        slots.retain(|&slot| !self.tabled_lately(slot, frame));
        let mut textures = self.textures.lock().unwrap_or_else(|e| e.into_inner());
        for &slot in &slots {
            textures.changed(slot, frame, frame + 1);
        }
        crate::tiles::STATS[10].fetch_add(slots.len() as u64, std::sync::atomic::Ordering::Relaxed);
        slots.len()
    }

    /// `VICTORY_REASK_BLANK=1` (off by default): see
    /// [`HostHeap::texture_slots_blank`].
    #[cfg(feature = "diagnostics")]
    fn reask_blank() -> bool {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ON.get_or_init(|| std::env::var_os("VICTORY_REASK_BLANK").is_some_and(|v| v == "1"))
    }

    /// Slots of placed textures that read zeros for good and that nothing
    /// asks for again, whose memory's first page is mapped now: up to
    /// [`Self::REASK_A_PASS`] made due from the next frame, about once a
    /// second (`VICTORY_REASK_BLANK=1`). Two classes of the census
    /// ([`HostHeap::placed_slot_census`]): (Z) shown, made level by level,
    /// showing no level and judged holding none at its last upload; (N)
    /// null and in no texture queue. Run 319 at the boat: about 384 and 795
    /// of 13,000 slots, never asked again by anything else (gfx41). A slot
    /// asked three times that is still blank is left alone for 30 s.
    /// Returns how many. (Diagnostics builds only for now: an experiment,
    /// built on the census's helpers.)
    #[cfg(feature = "diagnostics")]
    pub(crate) fn texture_slots_blank(&self, frame: u64) -> usize {
        use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
        static LAST: AtomicU64 = AtomicU64::new(0);
        static ASKED: Mutex<Option<std::collections::HashMap<u32, (u8, u64)>>> = Mutex::new(None);
        if self.sampler || !Self::reask_blank() {
            return 0;
        }
        let now = crate::host::now_ms();
        let last = LAST.load(Relaxed);
        if now.saturating_sub(last) < 1_000 || LAST.swap(now, Relaxed) != last {
            return 0;
        }
        let slots: Vec<(u32, u64)> = {
            let placed = self.placed.lock().unwrap_or_else(|e| e.into_inner());
            placed.by_slot.iter().map(|(&slot, &start)| (slot, start)).collect()
        };
        let keys: Vec<u64> = {
            let made = self.made.lock().unwrap_or_else(|e| e.into_inner());
            slots.iter().map(|&(slot, _)| made.get(slot as usize).copied().unwrap_or(0)).collect()
        };
        let queued: Vec<bool> = {
            let textures = self.textures.lock().unwrap_or_else(|e| e.into_inner());
            slots.iter().map(|&(slot, _)| textures.slots.contains_key(&slot)).collect()
        };
        let mut asked = ASKED.lock().unwrap_or_else(|e| e.into_inner());
        let asked = asked.get_or_insert_with(std::collections::HashMap::new);
        let mut due = Vec::new();
        let (mut z, mut n) = (0u64, 0u64);
        for (i, &(slot, start)) in slots.iter().enumerate() {
            if due.len() >= Self::REASK_A_PASS {
                break;
            }
            if self.tabled_lately(slot, frame) {
                continue;
            }
            let key = keys[i];
            let shows = key != 0
                && self.kept[(slot % KEPT_PIECES) as usize]
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .get((slot / KEPT_PIECES) as usize)
                    .is_some_and(Option::is_some);
            let class_z = shows
                && view_at(key as u32, (key >> 32) as u32)
                    .and_then(|view| match view {
                        View::Placed(false, resource, desc) => crate::resource::texture_at_made(
                            u64::from(desc[10]) | u64::from(desc[11]) << 32,
                            &resource,
                        ),
                        View::Shader(texture, _) => Some(texture as crate::object::This),
                        _ => None,
                    })
                    .and_then(|texture| {
                        let on_demand = crate::resource::host_tiled(texture)?;
                        let tiled = on_demand.tiled()?;
                        Some(tiled.first_shown().is_none() && tiled.held_now() == 0)
                    })
                    .unwrap_or(false);
            let class_n = !shows && key == 0 && !queued[i];
            if !(class_z || class_n) {
                asked.remove(&slot);
                continue;
            }
            let (times, since) = asked.get(&slot).copied().unwrap_or((0, 0));
            if times >= 3 && now.saturating_sub(since) < 30_000 {
                continue;
            }
            if !crate::texture::committed(start as *const u8, 1) {
                continue;
            }
            asked.insert(slot, (if times >= 3 { 1 } else { times + 1 }, now));
            if class_z {
                z += 1;
            } else {
                n += 1;
            }
            due.push(slot);
        }
        if due.is_empty() {
            return 0;
        }
        {
            let mut textures = self.textures.lock().unwrap_or_else(|e| e.into_inner());
            for &slot in &due {
                textures.changed(slot, frame, frame + 1);
            }
        }
        REASKED[0].fetch_add(z, Relaxed);
        REASKED[1].fetch_add(n, Relaxed);
        due.len()
    }

    /// Blank slots a pass asks again ([`HostHeap::texture_slots_blank`]).
    #[cfg(feature = "diagnostics")]
    const REASK_A_PASS: usize = 128;

    /// Textures a pass asks again for their levels
    /// ([`HostHeap::texture_slots_waiting`]): the first ones given tiles
    /// may take the room the others were asked for, and an upload that
    /// gives nothing is a whole texture staged and copied for nothing.
    const WAITING_A_PASS: usize = 128;

    pub(crate) fn texture_views_remade(&self) -> usize {
        use std::sync::atomic::Ordering::Relaxed;
        if self.sampler {
            return 0;
        }
        // The slots made again here are live slots of the heap the card
        // reads, and the making is the layer's own, at a moment the title
        // knows nothing of: a list already sent may be reading a slot while
        // it is written (Direct3D 12 asks that a descriptor a submitted
        // list reads is left alone until the list has run). Counted always;
        // with `VICTORY_VIEWS_REMADE_QUIET=1` the pass is put off while a
        // submission is in flight, and what is due stays due.
        let flying = crate::host::submissions_in_flight();
        if flying > 0 && views_remade_quiet() {
            if !RESHOWN.lock().unwrap_or_else(|e| e.into_inner()).is_empty() {
                VIEWS_REMADE[2].fetch_add(1, Relaxed);
            }
            return 0;
        }
        let starts = std::mem::take(&mut *RESHOWN.lock().unwrap_or_else(|e| e.into_inner()));
        if starts.is_empty() {
            return 0;
        }
        let slots: Vec<u32> = {
            let placed = self.placed.lock().unwrap_or_else(|e| e.into_inner());
            starts.iter().flat_map(|&start| placed.slots_at(start)).collect()
        };
        let made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        let mut remade = 0;
        for slot in slots {
            let Some(&key) = made.get(slot as usize) else {
                continue;
            };
            if key == 0 {
                continue;
            }
            let Some(view) = view_at(key as u32, (key >> 32) as u32) else {
                continue;
            };
            if let Some(kept) = make(&view, self.cpu(slot)) {
                self.keep(slot, kept);
                remade += 1;
            }
        }
        let before = VIEWS_REMADE[0].fetch_add(remade as u64, Relaxed);
        if flying > 0 {
            VIEWS_REMADE[1].fetch_add(remade as u64, Relaxed);
        }
        // Said at every 1,024 slots made again.
        if (before + remade as u64) / 1024 != before / 1024 {
            tracing::info!(
                "view slots of textures with levels on demand made again, since the start: {}, {} of them while a submission was in flight \
                 (a list already sent may have been reading the slot); {} passes put off for that (VICTORY_VIEWS_REMADE_QUIET=1: {})",
                before + remade as u64,
                VIEWS_REMADE[1].load(Relaxed),
                VIEWS_REMADE[2].load(Relaxed),
                if views_remade_quiet() { "on" } else { "off" }
            );
        }
        remade
    }

    /// The memory of the texture title slot `index` views is not mapped
    /// (any more): a host slot made from it becomes null again, so that
    /// the host copy can be let go (`crate::resource::let_go_idle`; a slot
    /// keeps what it views). True if the slot was made.
    pub(crate) fn texture_slot_gone(&self, index: u32) -> bool {
        let mut made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        if made.get(index as usize).is_none_or(|&key| key == 0) {
            return false;
        }
        // (Neptune) As a slot made stale: keep showing its host copy for a while.
        let unmade = if !self.stale_kept(&mut made, index) {
            self.unmake(&mut made, index);
            true
        } else {
            false
        };
        drop(made);
        if unmade {
            self.forget_copied(index);
        }
        STALE[4].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        true
    }

    /// Clears the cached raw-copy fingerprint for `index` so a subsequent
    /// raw-byte copy back to an earlier record is not mistakenly skipped.
    /// Must never be called while holding `self.made`.
    fn forget_copied(&self, index: u32) {
        {
            let mut copied = self.copied.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(slot) = copied.get_mut(index as usize) {
                *slot = 0;
            }
        }
        // `VICTORY_SYNC_SKIP=1`: the page the slot is on is no longer the
        // page whose records were all as last mirrored, whatever its bytes
        // say (the lock of `copied` is let go first: the pass takes it
        // under its own, and never this one under it).
        if self.skip_live.load(std::sync::atomic::Ordering::Acquire) {
            let mut forgotten = self.forgotten.lock().unwrap_or_else(|e| e.into_inner());
            if forgotten.0.len() >= FORGOTTEN_MAX {
                forgotten.0.clear();
                forgotten.1 = true;
            } else if !forgotten.1 {
                forgotten.0.push(index);
            }
        }
    }

    /// (Neptune) Slot `index`, whose placed texture view a newer view made stale: if it shows
    /// a texture, it goes on showing it, counted as not made, for [`stale_keep_ms`]; true then.
    /// The caller holds `made`.
    fn stale_kept(&self, made: &mut [u64], index: u32) -> bool {
        use std::sync::atomic::Ordering::Relaxed;
        let ms = stale_keep_ms();
        let Some(at) = self.stale_at.get(index as usize) else {
            return false;
        };
        let key = made.get(index as usize).copied().unwrap_or(0);
        if ms == 0
            || key == 0
            || !view_at(key as u32, (key >> 32) as u32).as_ref().is_some_and(shows_texture)
        {
            return false;
        }
        if self.kept[(index % KEPT_PIECES) as usize]
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get((index / KEPT_PIECES) as usize)
            .is_none_or(Option::is_none)
        {
            return false;
        }
        made[index as usize] = 0;
        if let Some(now) = self.made_now.get(index as usize) {
            now.store(0, std::sync::atomic::Ordering::Release);
        }
        let tick = (crate::host::now_ms() / 100) as u32 + 1;
        at.store(tick, Relaxed);
        self.stale_line.lock().unwrap_or_else(|e| e.into_inner()).push_back((index, tick, key));
        STALE_KEPT[0].fetch_add(1, Relaxed);
        true
    }

    /// (Neptune) View heaps only: expire kept stale slots (texture pass upkeep).
    pub(crate) fn texture_stale_expire(&self) {
        if !self.sampler {
            self.stale_expire();
        }
    }

    /// (Neptune) The slots kept past their view ([`HostHeap::stale_kept`]) whose time is up
    /// and that were not made again: null now, as they would have been at once.
    fn stale_expire(&self) {
        use std::sync::atomic::Ordering::Relaxed;
        let now = (crate::host::now_ms() / 100) as u32 + 1;
        let keep = (stale_expire_ms() / 100) as u32;
        let due: Vec<(u32, u32, u64)> = {
            let mut line = self.stale_line.lock().unwrap_or_else(|e| e.into_inner());
            let n = line.iter().take_while(|&&(_, tick, _)| now.saturating_sub(tick) >= keep).count();
            line.drain(..n).collect()
        };
        if due.is_empty() {
            return;
        }
        let made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        for (index, tick, key) in due {
            let Some(at) = self.stale_at.get(index as usize) else {
                continue;
            };
            if at.load(Relaxed) != tick {
                continue;
            }
            at.store(0, Relaxed);
            if made.get(index as usize).copied().unwrap_or(0) != 0 {
                continue;
            }
            match view_at(key as u32, (key >> 32) as u32) {
                Some(view) => null_for(&view, self.cpu(index)),
                None => null_view(self.cpu(index)),
            }
            self.keep(index, None);
            STALE_KEPT[1].fetch_add(1, Relaxed);
        }
    }

    /// Makes host slot `index` null again, as it is before its view is
    /// made: a null view of the kind it held.
    fn unmake(&self, made: &mut [u64], index: u32) {
        if let Some(at) = self.stale_at.get(index as usize) {
            at.store(0, std::sync::atomic::Ordering::Relaxed);
        }
        let Some(key) = made.get_mut(index as usize).map(std::mem::take) else {
            return;
        };
        self.set_now(index, 0);
        if key == 0 {
            return;
        }
        match view_at(key as u32, (key >> 32) as u32) {
            Some(view) => null_for(&view, self.cpu(index)),
            None => null_view(self.cpu(index)),
        }
        self.keep(index, None);
    }

    /// Title slot `index` is a table's ([`HostHeap::tabled`]). `read`: a
    /// draw read it through the table and brought what it views up to
    /// date, so the slot leaves the queue of textures picked by index; the
    /// caller makes the host slot in place ([`HostHeap::mirror`]), as the
    /// pass would have, for a shader that picks it by index all the same.
    pub(crate) fn texture_slot_tabled(&self, index: u32, read: bool) {
        self.tabled_in(index, read, crate::frame::current());
    }

    /// [`HostHeap::texture_slot_tabled`] in frame `frame`.
    fn tabled_in(&self, index: u32, read: bool, frame: u64) {
        use std::sync::atomic::Ordering::Relaxed;
        let Some(stamp) = self.tabled.get(index as usize) else {
            return;
        };
        let now = (frame as u32).wrapping_add(1) & !TABLED_READ;
        let old = stamp.load(Relaxed);
        if !read {
            if old & !TABLED_READ != now {
                stamp.store(now, Relaxed);
            }
            return;
        }
        // Once per slot and frame: tables are read by every draw.
        if old != now | TABLED_READ {
            stamp.store(now | TABLED_READ, Relaxed);
            if tabled_out() {
                let mut textures = self.textures.lock().unwrap_or_else(|e| e.into_inner());
                if textures.slots.remove(&index).is_some() {
                    TABLED_WRITES[1].fetch_add(1, Relaxed);
                }
            }
        }
    }

    /// Whether title slot `index` was a table's within the last
    /// [`TABLED_FRAMES`] frames before `frame` (never, if such slots are
    /// to be queued as any other).
    fn tabled_lately(&self, index: u32, frame: u64) -> bool {
        let stamp = self.tabled_stamp(index) & !TABLED_READ;
        let now = (frame as u32).wrapping_add(1) & !TABLED_READ;
        tabled_out() && stamp != 0 && u64::from(now.wrapping_sub(stamp)) <= TABLED_FRAMES
    }

    /// What `tabled` holds for title slot `index`; 0: never a table's.
    fn tabled_stamp(&self, index: u32) -> u32 {
        self.tabled
            .get(index as usize)
            .map_or(0, |s| s.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// The queue's part of a write of title slot `index` in `frame`:
    /// `texture`, whether it now holds a view of a texture the title may
    /// fill; `seen` as for [`HostHeap::note_buffer`].
    fn queue_texture(&self, index: u32, texture: bool, seen: bool, frame: u64) {
        if PUBLISHING.get() {
            return;
        }
        let stamp = if tabled_out() { self.tabled_stamp(index) } else { 0 };
        let now = (frame as u32).wrapping_add(1) & !TABLED_READ;
        // A table's slot lately: the draw that reads it uploads its
        // texture, so its write waits for that draw.
        let lately = stamp != 0 && u64::from(now.wrapping_sub(stamp & !TABLED_READ)) <= TABLED_FRAMES;
        // Made now by a draw of this frame that read it through a table:
        // up to date.
        let read_now = seen && stamp == now | TABLED_READ;
        let mut textures = self.textures.lock().unwrap_or_else(|e| e.into_inner());
        if texture && !read_now {
            let due = if lately && !seen {
                TABLED_WRITES[0].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                frame + TABLED_GRACE
            } else {
                0
            };
            textures.written(index, frame, due, seen);
        } else {
            textures.remove(index);
        }
    }

    /// The title slots that hold buffer views.
    pub(crate) fn buffer_slots(&self) -> Vec<u32> {
        let buffers = self.buffers.lock().unwrap_or_else(|e| e.into_inner());
        buffers.iter().copied().collect()
    }

    /// The title slots whose buffer view was written, or went, since the
    /// last call.
    pub(crate) fn buffer_changes(&self) -> Vec<u32> {
        let mut changed = self.changed.lock().unwrap_or_else(|e| e.into_inner());
        std::mem::take(&mut *changed).into_iter().collect()
    }

    /// Slot `index` is to be looked at by the next pass over buffer views
    /// ([`heap_fast`], from myokex/victory-amd, GPL-3.0-or-later).
    pub(crate) fn look_again(&self, index: u32) {
        self.changed.lock().unwrap_or_else(|e| e.into_inner()).insert(index);
    }

    /// What host slot `index` is made from now, for a look without the lock
    /// ([`heap_fast`]).
    fn set_now(&self, index: u32, key: u64) {
        if let Some(now) = self.made_now.get(index as usize) {
            now.store(key, std::sync::atomic::Ordering::Release);
        }
    }

    /// [`HostHeap::mirror`] for the pass over the heap's buffer views, which
    /// has the slot from the set of changed ones already and does not put it
    /// back there ([`heap_fast`]).
    pub(crate) fn mirror_for_pass(&self, index: u32, handle: u64) -> Option<View> {
        if index >= self.count {
            return None;
        }
        // SAFETY: the handle is a descriptor slot in title memory.
        let record = unsafe { (handle as *const [u32; 3]).read_unaligned() };
        if let Some(view) = self.made_already(index, record) {
            return Some(view);
        }
        self.mirror(index, handle, true)
    }

    /// The view of `record` if host slot `index` is made from it: what the
    /// locked way answers then, without the lock ([`heap_fast`]).
    fn made_already(&self, index: u32, [tag, i, generation]: [u32; 3]) -> Option<View> {
        if tag != VIEW_TAG || !heap_fast() {
            return None;
        }
        let key = u64::from(generation) << 32 | u64::from(i);
        if self.made_now.get(index as usize)?.load(std::sync::atomic::Ordering::Acquire) != key {
            return None;
        }
        let view = view_at(i, generation)?;
        MADE_ALREADY.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Some(view)
    }

    /// Records what title slot `index` now holds for shaders that pick
    /// buffers from the heap: its element stride in the table, and whether
    /// it is a buffer view at all.
    /// `seen`: the slot was not written now, a draw or a pass made its
    /// host slot from what it held.
    /// Returns the title slots whose placed texture view the write made
    /// stale ([`Spans`]): out of the queue of textures already, their host
    /// slots are the caller's to make null (it holds `made`).
    fn note_buffer(&self, index: u32, view: Option<&View>, seen: bool) -> Vec<u32> {
        if self.sampler {
            return Vec::new();
        }
        // Measured for the texture side of the same gap (textures a shader
        // picks by a computed index are neither made, if placed, nor
        // uploaded): slots written with a placed texture view, and with a
        // view of a texture object.
        let texture = match view {
            Some(View::Placed(false, resource, _)) if resource[0] != 1 => {
                PLACED_TEXTURE_SLOTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                true
            }
            Some(View::Shader(r, _)) if crate::resource::buffer_bytes(*r as crate::object::This).is_none() => {
                OBJECT_TEXTURE_SLOTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                true
            }
            _ => false,
        };
        self.queue_texture(index, texture, seen, crate::frame::current());
        // The memory a placed texture view describes. Not for a slot
        // tables read (thousands of writes a frame, each read by its
        // draw): no pass looks at it, and the same texture's view in a
        // slot shaders pick by index says what it says.
        let placed_view = match view {
            Some(View::Placed(false, resource, desc))
                if resource[0] != 1 && !self.tabled_lately(index, crate::frame::current()) =>
            {
                // (And the level the view starts at: word 4 of a texture
                // view's description, after format, dimension, mapping
                // and a pad.)
                Some((resource, u64::from(desc[10]) | u64::from(desc[11]) << 32, desc[4]))
            }
            _ => None,
        };
        let stale = {
            use std::sync::atomic::Ordering::Relaxed;
            let mut placed = self.placed.lock().unwrap_or_else(|e| e.into_inner());
            let span = placed_view.and_then(|(resource, start, first)| {
                Some((start, start.saturating_add(placed.bytes(resource)?), first))
            });
            match span {
                Some((start, end, first)) => {
                    SPANNED[0].fetch_min(start, Relaxed);
                    SPANNED[1].fetch_max(end, Relaxed);
                    placed.rule = stale_rule();
                    let stale = placed.note(index, start, end, !seen);
                    placed.shows(index, first);
                    stale
                }
                None => {
                    placed.forget(index);
                    Vec::new()
                }
            }
        };
        if !stale.is_empty() {
            STALE[0].fetch_add(stale.len() as u64, std::sync::atomic::Ordering::Relaxed);
            let mut textures = self.textures.lock().unwrap_or_else(|e| e.into_inner());
            for &slot in &stale {
                textures.remove(slot);
            }
        }
        let (stride, kind) = view.map_or((None, 0), view_stride_and_kind);
        self.write_stride(index, stride.unwrap_or(0) | kind);
        let range = view.and_then(buffer_range);
        if let Some((_, _, data)) = &self.views
            && index < victory_shader::emit::SLOT_VIEWS_COUNT
        {
            // SAFETY: inside the mapping; a whole slot, written at once:
            // the address, the byte length and the element stride.
            unsafe {
                let offset = index as usize * victory_shader::emit::SLOT_VIEW_BYTES as usize;
                let at = (*data as *mut u8).add(offset).cast::<u32>();
                let (address, len) = range.unwrap_or((0, 0));
                at.write_volatile(address as u32);
                at.add(1).write_volatile((address >> 32) as u32);
                at.add(2).write_volatile(len as u32);
                at.add(3).write_volatile(stride.unwrap_or(0));
            };
        }
        let mut buffers = self.buffers.lock().unwrap_or_else(|e| e.into_inner());
        let was = if stride.is_some() {
            buffers.insert(index);
            true
        } else {
            buffers.remove(&index)
        };
        if was {
            self.changed
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(index);
        }
        stale
    }

    /// Gives back `n` dynamic slots from `first` (an index [`dynamic`]
    /// returned) when `id` is this heap's. A list may outlive the title heap
    /// it took from: if a later host heap is made at the same address, a
    /// stale release names the old heap, and must not free the new one's
    /// slots ([`NEXT_ID`]).
    ///
    /// [`dynamic`]: HostHeap::dynamic
    #[cfg_attr(not(test), allow(dead_code))] // tests; lists use `release_many`
    pub(crate) fn release(&self, id: u64, first: u32, n: u32) {
        self.release_many(id, &[(first, n)]);
    }

    /// Gives back a batch of `(first, n)` dynamic slot ranges under one lock,
    /// when `id` is this heap's. A stale identity frees nothing
    /// ([`HostHeap::release`]).
    pub(crate) fn release_many(&self, id: u64, ranges: &[(u32, u32)]) {
        if id != self.id || ranges.is_empty() {
            return;
        }
        let mut guard = self.next.lock().unwrap_or_else(|e| e.into_inner());
        let mut given = 0u32;
        for &(first, n) in ranges {
            let Some(at) = first.checked_sub(self.count) else {
                continue;
            };
            if (at as usize) < guard.1.len {
                given += guard.1.clear_taken(at as usize, n as usize);
            }
        }
        if given != 0 {
            self.free.fetch_add(given, std::sync::atomic::Ordering::Relaxed);
            self.too_long.store(u32::MAX, std::sync::atomic::Ordering::Relaxed);
        }
    }

    /// Writes `word` (stride | format kind) for view-heap slot `index` into
    /// the host's [`victory_shader::emit::SLOT_STRIDES`] table.
    ///
    /// From codec-d/cool_fox (`f4b48ad`), GPL-3.0-or-later. Dynamic table
    /// snapshots and the title heap share this table; [`SLOT_TABLE_STRIDES`]
    /// only changes which shaders bind it.
    ///
    /// [`SLOT_TABLE_STRIDES`]: victory_shader::emit::SLOT_TABLE_STRIDES
    #[inline]
    fn write_stride(&self, index: u32, word: u32) {
        if let Some((_, _, data)) = &self.strides
            && index < victory_shader::emit::SLOT_STRIDES_COUNT
        {
            // SAFETY: inside the mapping; shaders read it while we write (a
            // single aligned dword: either value is one the slot had, and
            // dynamic slots are exclusively owned until submission finishes).
            unsafe { (*data as *mut u32).add(index as usize).write_volatile(word) };
        }
    }

    /// Makes slot `index` (a dynamic one) from `view`; a null view if the
    /// host cannot.
    pub(crate) fn make_at(&self, index: u32, view: &View) {
        let kept = make(view, self.cpu(index));
        if kept.is_none() {
            null_for(view, self.cpu(index));
        }
        self.write_stride(index, if kept.is_some() { view_stride_word(view) } else { 0 });
        self.keep(index, kept.flatten());
    }

    /// Makes slot `index` read nothing: a null view, or a plain sampler.
    pub(crate) fn make_null(&self, index: u32) {
        if self.sampler {
            self.null_sampler(index);
        } else {
            null_view(self.cpu(index));
            self.write_stride(index, 0);
        }
        self.keep(index, None);
    }

    /// Slot `index` now views `resource` (or nothing of the host's).
    fn keep(&self, index: u32, resource: Option<ID3D12Resource>) {
        if resource.is_some()
            && let Some(at) = self.stale_at.get(index as usize)
            && at.load(std::sync::atomic::Ordering::Relaxed) != 0
        {
            at.store(0, std::sync::atomic::Ordering::Relaxed);
            STALE_KEPT[2].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        #[cfg(feature = "diagnostics")]
        LOCKS[10].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let piece = &self.kept[(index % KEPT_PIECES) as usize];
        let at = (index / KEPT_PIECES) as usize;
        if heap_locks() {
            let (old, lean) = {
                let mut kept = locked(piece, 11);
                match kept.get_mut(at) {
                    Some(slot) => {
                        let lean = slot
                            .as_ref()
                            .is_some_and(|old| crate::host::slot_rewritten(old, resource.as_ref()));
                        (std::mem::replace(slot, resource), lean)
                    }
                    None => (None, false),
                }
            };
            // A running submission may still read the old resource through
            // this slot. (Outside the lock: letting go takes another lock,
            // or frees a host resource.) The same object written again is
            // held by the slot's new reference: the old one goes now.
            if let Some(old) = old {
                if lean {
                    drop(old);
                } else {
                    crate::host::retire(old);
                }
            }
            return;
        }
        // As before: one line for the whole heap, held across the letting
        // go. (The line's waits are the ones counted; the piece's lock is
        // free under it.)
        let _one = locked(&self.kept_one, 11);
        let mut kept = piece.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(slot) = kept.get_mut(at) {
            let lean = slot
                .as_ref()
                .is_some_and(|old| crate::host::slot_rewritten(old, resource.as_ref()));
            // A running submission may still read the old resource through
            // this slot (the same object written again: held by the new
            // reference, the old one goes now).
            if let Some(old) = std::mem::replace(slot, resource) {
                if lean {
                    drop(old);
                } else {
                    crate::host::retire(old);
                }
            }
        }
    }

    /// Makes slot `index` (a dynamic one) a raw buffer view of `len` bytes
    /// of `buffer` from byte `offset` (a multiple of 16): a root SRV with a
    /// size, whose reads past it return zeros instead of reaching whatever
    /// the host placed after the buffer.
    pub(crate) fn raw_at(&self, index: u32, buffer: &ID3D12Resource, offset: u64, len: u64) {
        let Some(host) = host() else { return };
        let elements = (len / 4).clamp(1, u64::from(u32::MAX)) as u32;
        let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: DXGI_FORMAT_R32_TYPELESS,
            ViewDimension: D3D12_SRV_DIMENSION_BUFFER,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                Buffer: D3D12_BUFFER_SRV {
                    FirstElement: offset / 4,
                    NumElements: elements,
                    StructureByteStride: 0,
                    Flags: D3D12_BUFFER_SRV_FLAG_RAW,
                },
            },
        };
        // SAFETY: a slot of our heap and a live buffer covering the range.
        unsafe {
            host.device
                .CreateShaderResourceView(buffer, Some(&desc), self.cpu(index))
        };
        // (Bound by its handle, not read by index.) A recycled slot must not
        // keep a typed integer kind from its previous view.
        self.write_stride(index, 1);
        self.keep(index, Some(buffer.clone()));
    }

    /// Makes slot `index` (a dynamic one) a raw buffer view that reads
    /// zeros.
    pub(crate) fn null_raw_at(&self, index: u32) {
        null_buffer_view(self.cpu(index));
        self.write_stride(index, 0);
        self.keep(index, None);
    }

    /// Makes slot `index` (a dynamic one) a raw unordered access view of
    /// `len` bytes of `buffer` from byte `offset` (a multiple of 16): a
    /// root UAV with a size, whose accesses past it do nothing instead of
    /// reaching whatever the host placed after the buffer.
    pub(crate) fn raw_uav_at(&self, index: u32, buffer: &ID3D12Resource, offset: u64, len: u64) {
        let Some(host) = host() else { return };
        let elements = (len / 4).clamp(1, u64::from(u32::MAX)) as u32;
        let desc = D3D12_UNORDERED_ACCESS_VIEW_DESC {
            Format: DXGI_FORMAT_R32_TYPELESS,
            ViewDimension: D3D12_UAV_DIMENSION_BUFFER,
            Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 {
                Buffer: D3D12_BUFFER_UAV {
                    FirstElement: offset / 4,
                    NumElements: elements,
                    StructureByteStride: 0,
                    CounterOffsetInBytes: 0,
                    Flags: D3D12_BUFFER_UAV_FLAG_RAW,
                },
            },
        };
        // SAFETY: a slot of our heap and a live buffer covering the range.
        unsafe {
            host.device.CreateUnorderedAccessView(
                buffer,
                None::<&ID3D12Resource>,
                Some(&desc),
                self.cpu(index),
            )
        };
        self.write_stride(index, 1);
        self.keep(index, Some(buffer.clone()));
    }

    /// Makes slot `index` (a dynamic one) a raw unordered access view of
    /// nothing: reads give zeros, writes are dropped.
    pub(crate) fn null_raw_uav_at(&self, index: u32) {
        self.write_stride(index, 0);
        self.keep(index, None);
        let Some(host) = host() else { return };
        let desc = D3D12_UNORDERED_ACCESS_VIEW_DESC {
            Format: DXGI_FORMAT_R32_TYPELESS,
            ViewDimension: D3D12_UAV_DIMENSION_BUFFER,
            Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 {
                Buffer: D3D12_BUFFER_UAV {
                    NumElements: 1,
                    Flags: D3D12_BUFFER_UAV_FLAG_RAW,
                    ..Default::default()
                },
            },
        };
        // SAFETY: a slot of our heap; a null resource is allowed with a desc.
        unsafe {
            host.device.CreateUnorderedAccessView(
                None::<&ID3D12Resource>,
                None::<&ID3D12Resource>,
                Some(&desc),
                self.cpu(index),
            )
        };
    }

    /// The shader-visible handle of slot `index`.
    pub(crate) fn gpu_handle(&self, index: u32) -> D3D12_GPU_DESCRIPTOR_HANDLE {
        // SAFETY: a live shader-visible heap.
        let start = unsafe { self.heap.GetGPUDescriptorHandleForHeapStart().ptr };
        D3D12_GPU_DESCRIPTOR_HANDLE {
            ptr: start + u64::from(index) * u64::from(self.step),
        }
    }

    /// Makes slot `index` (a dynamic one) a constant buffer view of host
    /// memory (the list's own, which it holds).
    pub(crate) fn constant_at(&self, index: u32, gpu: u64, size: u32) {
        self.write_stride(index, 0);
        self.keep(index, None);
        let Some(host) = host() else { return };
        let desc = D3D12_CONSTANT_BUFFER_VIEW_DESC {
            BufferLocation: gpu,
            SizeInBytes: constant_view_size(size),
        };
        // SAFETY: a slot of our heap; the memory is the caller's.
        unsafe {
            host.device
                .CreateConstantBufferView(Some(&desc), self.cpu(index))
        };
    }

    fn cpu(&self, index: u32) -> D3D12_CPU_DESCRIPTOR_HANDLE {
        D3D12_CPU_DESCRIPTOR_HANDLE {
            ptr: self.cpu + index as usize * self.step as usize,
        }
    }

    /// For a slot on a page of the title's heap that changed with no call
    /// (`super::sync_heaps`: the title copies records into its heap as
    /// bytes): [`HostHeap::mirror`], if the `bytes` bytes of the record at
    /// `handle` are not the ones this last saw there. True if it did.
    ///
    /// The page says only that something on it was written, and `mirror`
    /// by itself would take every buffer or placed-texture record on it for
    /// newly written each time (it leaves such a slot unmade until a draw
    /// or a pass uses it): the texture queue's entry for the slot would
    /// start again, and the buffer pass would look at 2,048 slots for one
    /// that changed.
    /// `record`: the record's bytes as the caller read them (through the
    /// kernel, which fails on a page the title unmapped meanwhile where a
    /// read in place would fault: the title unmaps heap pages too).
    pub(crate) fn mirror_copied(&self, index: u32, handle: u64, record: &[u8]) -> bool {
        if index >= self.count {
            return false;
        }
        // A slot draws read through a table lately is left to its draws,
        // as the passes over slots picked by index leave it
        // (`texture_slots_remapped`, `slots_written_under`): the title
        // writes its per-draw tables into the same heap every frame, and
        // each draw makes what its table shows in a slot of its own. Those
        // were most of the 26,000 to 43,000 records a frame this pass
        // mirrored in run 200 and in the play session after it, each then
        // made and brought up to date once more by the pass over buffer
        // views (some 50 ms a frame). `VICTORY_HEAP_SYNC_TABLES=1`: they
        // are mirrored too, as in run 200.
        if !sync_tables() && self.tabled_lately(index, crate::frame::current()) {
            COPIED_TABLED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            return false;
        }
        let n = record.len();
        // Never 0, which is "never looked at". (A multiply-and-fold over
        // the record's words: BLAKE3 here was most of the 35 to 42 ms a
        // frame this pass took over some 250,000 to 300,000 records, run
        // 200.)
        let print = record_print(record) | 1;
        {
            let mut copied = self.copied.lock().unwrap_or_else(|e| e.into_inner());
            if copied.is_empty() {
                copied.resize(self.count as usize, 0);
            }
            let Some(last) = copied.get_mut(index as usize) else {
                return false;
            };
            // A slot never looked at that holds nothing: as it was.
            if *last == print || (*last == 0 && record[..n].iter().all(|&b| b == 0)) {
                return false;
            }
            *last = print;
        }
        self.mirror(index, handle, false);
        true
    }

    /// [`HostHeap::mirror_copied`] for every record of one changed page of
    /// the title's heap (`super::sync_heaps`): title slots `slots`, the
    /// record of slot `i` at title address `start + i * step`, and `page`
    /// the bytes read from title address `from` on. Returns the records
    /// looked at and those mirrored.
    ///
    /// The same records are mirrored as one by one. What differs is the
    /// work for the others, which are nearly all of them (some 330,000
    /// looked at a frame for 14,000 mirrored, 16 ms, run 225): the lock of
    /// the fingerprints is taken once for the page and not once for each
    /// record, and a record whose fingerprint is the one last seen is done
    /// with before the question whether its slot was a table's lately. So
    /// the count of slots "left to the draws" is now of records that
    /// changed, not of every record on the page. The slots to mirror are
    /// made after the page's walk, in slot order as before.
    pub(crate) fn mirror_copied_page(
        &self,
        slots: std::ops::Range<u64>,
        (start, step): (u64, u64),
        from: usize,
        page: &[u8],
    ) -> (u64, u64) {
        let (frame, tables) = (crate::frame::current(), sync_tables());
        let mut looked = 0u64;
        let mut due: Vec<(u32, u64)> = Vec::new();
        let walking = std::time::Instant::now();
        {
            let mut copied = self.copied.lock().unwrap_or_else(|e| e.into_inner());
            if copied.is_empty() {
                copied.resize(self.count as usize, 0);
            }
            for index in slots {
                let handle = start + index * step;
                // A record that straddles the range's ends is left to the
                // range that holds its first byte.
                let Some(at) = (handle as usize).checked_sub(from) else {
                    continue;
                };
                let Some(record) = page.get(at..at + step as usize) else {
                    continue;
                };
                looked += 1;
                // None past the host heap's slots, as `mirror_copied`.
                let Some(last) = copied.get_mut(index as usize) else {
                    continue;
                };
                // Never 0, which is "never looked at".
                let print = record_print(record) | 1;
                // The record last seen, or a slot never looked at that
                // holds nothing: as it was.
                if *last == print || (*last == 0 && record.iter().all(|&b| b == 0)) {
                    continue;
                }
                // A table's slot lately: left to its draws, and looked at
                // again next time.
                if !tables && self.tabled_lately(index as u32, frame) {
                    COPIED_TABLED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    continue;
                }
                *last = print;
                due.push((index as u32, handle));
            }
        }
        let making = std::time::Instant::now();
        for &(index, handle) in &due {
            #[cfg(feature = "diagnostics")]
            MIRROR_HOW.with(|how| how.set(MIRROR_UNSET));
            #[cfg(feature = "diagnostics")]
            let one = std::time::Instant::now();
            self.mirror(index, handle, false);
            #[cfg(feature = "diagnostics")]
            mirror_counted(one.elapsed().as_micros() as u64);
        }
        super::SYNC_PARTS[2].fetch_add((making - walking).as_micros() as u64, std::sync::atomic::Ordering::Relaxed);
        super::SYNC_PARTS[3].fetch_add(making.elapsed().as_micros() as u64, std::sync::atomic::Ordering::Relaxed);
        (looked, due.len() as u64)
    }

    /// `VICTORY_SYNC_SKIP=1` ([`sync_skip`]): the start of pass `pass` over
    /// this heap's changed pages (`super::sync_heaps`), the title heap's
    /// first record at `start`, one every `step` bytes. The slots whose
    /// fingerprint was forgotten since the last pass
    /// ([`HostHeap::forget_copied`]) are walked again, and their pages are
    /// not skipped whatever their bytes say: those slots are not as last
    /// mirrored any more, though the title's bytes there did not change.
    pub(crate) fn skip_begin(&self, (start, step): (u64, u64), pass: u64) {
        use std::sync::atomic::Ordering::{Relaxed, Release};
        self.skip_live.store(true, Release);
        let (forgotten, overflow) = {
            let mut forgotten = self.forgotten.lock().unwrap_or_else(|e| e.into_inner());
            (std::mem::take(&mut forgotten.0), std::mem::replace(&mut forgotten.1, false))
        };
        let mut skip = self.skip.lock().unwrap_or_else(|e| e.into_inner());
        skip.pass = pass;
        skip.size(self.count);
        if overflow {
            skip.clear_pages();
        }
        let page_of = |at: u64| at as usize & !(crate::watch::PAGE - 1);
        for index in forgotten {
            if let Some(held) = skip.held.get_mut(index as usize) {
                *held = HELD_WALK;
            }
            let first = start + u64::from(index) * step;
            for at in [first, first + step.max(1) - 1] {
                if let Some(page) = skip.pages.get_mut(&page_of(at)) {
                    page.walk = true;
                }
            }
            SKIP_COUNTS[4].fetch_add(1, Relaxed);
        }
    }

    /// `VICTORY_SYNC_SKIP=1`: [`HostHeap::mirror_copied_page`] for a page
    /// whose bytes are compared with the copy last read of it (kept here,
    /// per page of this heap's title memory). Best adaptations: no
    /// `table_buffers` branch; dues call [`HostHeap::mirror`] (HEAP_FAST
    /// `made_already` still applies); `Due` carries the fingerprint for
    /// unseen-nothing slots as in victory-amd.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn mirror_copied_page_skip(
        &self,
        slots: std::ops::Range<u64>,
        (start, step): (u64, u64),
        from: usize,
        page: &[u8],
        straddling: impl Fn(u64, &mut [u8; 32]) -> bool,
        frame: u64,
        revisit: bool,
        due: &mut Vec<Due>,
    ) -> Skipped {
        let tables = sync_tables();
        let now = (frame as u32).wrapping_add(1) & !TABLED_READ;
        let mut out = Skipped::default();
        let key = from & !(crate::watch::PAGE - 1);
        let mut guard = self.skip.lock().unwrap_or_else(|e| e.into_inner());
        let skip = &mut *guard;
        skip.size(self.count);
        let pass = skip.pass;
        let before = skip
            .pages
            .get(&key)
            .filter(|kept| kept.from == from && kept.bytes.len() == page.len())
            .map(|kept| (difference(&kept.bytes, page), kept.walk, kept.oldest));
        if let Some((diff, walk, oldest)) = before
            && page_skips(diff.is_none(), walk, oldest, now)
        {
            if let Some(kept) = skip.pages.get_mut(&key) {
                kept.pass = pass;
            }
            out.page_skipped = true;
            return out;
        }
        if revisit && !matches!(before, Some((None, ..))) {
            return out;
        }
        let diff = before.map(|(diff, ..)| diff);
        let held = &mut skip.held;
        let step_len = step as usize;
        due.clear();
        let walking = std::time::Instant::now();
        {
            let mut copied = self.copied.lock().unwrap_or_else(|e| e.into_inner());
            if copied.is_empty() {
                copied.resize(self.count as usize, 0);
            }
            for index in slots.clone() {
                let i = index as usize;
                if i >= held.len() {
                    continue;
                }
                let handle = start + index * step;
                let at = (handle as usize).checked_sub(from);
                let unchanged = diff.is_some_and(|diff| at.is_some_and(|at| record_unchanged(at, step_len, page.len(), diff)));
                if unchanged {
                    match held_unchanged(held[i], now) {
                        Unchanged::Settled if revisit || copied.get(i).is_some_and(|&print| print != 0) => {
                            out.unchanged += 1;
                            continue;
                        }
                        Unchanged::Settled => {}
                        Unchanged::Deferred => {
                            out.deferred += 1;
                            continue;
                        }
                        Unchanged::Walk if revisit && held[i] == HELD_WALK => {
                            out.unchanged += 1;
                            continue;
                        }
                        Unchanged::Walk => {}
                    }
                }
                let mut whole = [0u8; 32];
                let record = match at.and_then(|at| page.get(at..at + step_len)) {
                    Some(record) => record,
                    None => {
                        if step_len > whole.len() || !straddling(handle, &mut whole) {
                            held[i] = HELD_WALK;
                            continue;
                        }
                        &whole[..step_len]
                    }
                };
                out.looked += 1;
                let Some(last) = copied.get_mut(i) else {
                    held[i] = HELD_WALK;
                    continue;
                };
                let Some(header) = record.first_chunk::<12>() else {
                    held[i] = HELD_WALK;
                    continue;
                };
                let print = record_print(record) | 1;
                if *last == print {
                    held[i] = HELD_SETTLED;
                    continue;
                }
                if !tables && self.tabled_lately(index as u32, frame) {
                    COPIED_TABLED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    held[i] = deferred_stamp(self.tabled_stamp(index as u32));
                    continue;
                }
                let words = |at: usize| u32::from_le_bytes([header[at], header[at + 1], header[at + 2], header[at + 3]]);
                let unseen_nothing = *last == 0 && record.iter().all(|&b| b == 0);
                if !unseen_nothing {
                    *last = print;
                }
                held[i] = HELD_SETTLED;
                due.push((index as u32, handle, [words(0), words(4), words(8)], print, unseen_nothing));
            }
        }
        let page_end = from + page.len();
        let (mut walk, mut oldest) = (false, 0u32);
        for index in slots {
            let handle = (start + index * step) as usize;
            if handle < from || handle + step_len > page_end {
                walk = true;
            }
            match held.get(index as usize).copied() {
                None | Some(HELD_WALK) => walk = true,
                Some(HELD_SETTLED) => {}
                Some(stamp) => oldest = older_stamp(oldest, stamp, now),
            }
        }
        skip.keep(key, from, page, walk, oldest, pass);
        drop(guard);
        let making = std::time::Instant::now();
        let (looked, mirrored) = self.mirror_due(due, out.looked);
        super::SYNC_PARTS[2].fetch_add((making - walking).as_micros() as u64, std::sync::atomic::Ordering::Relaxed);
        super::SYNC_PARTS[3].fetch_add(making.elapsed().as_micros() as u64, std::sync::atomic::Ordering::Relaxed);
        out.looked = looked;
        out.mirrored = mirrored;
        out
    }

    /// The second half of [`HostHeap::mirror_copied_page`], for
    /// [`HostHeap::mirror_copied_page_skip`]: dues mirrored via
    /// [`HostHeap::mirror`] (HEAP_FAST `made_already` still applies).
    fn mirror_due(&self, due: &[Due], looked: u64) -> (u64, u64) {
        if due.is_empty() {
            return (looked, 0);
        }
        let mut mirrored = 0u64;
        let mut seen: Vec<(u32, u64)> = Vec::new();
        for &(index, handle, _words, print, unseen_nothing) in due {
            if unseen_nothing {
                let made = self.made.lock().unwrap_or_else(|e| e.into_inner());
                if made.get(index as usize).is_none_or(|&key| key == 0) {
                    continue;
                }
                drop(made);
                seen.push((index, print));
            }
            #[cfg(feature = "diagnostics")]
            MIRROR_HOW.with(|how| how.set(MIRROR_UNSET));
            #[cfg(feature = "diagnostics")]
            let one = std::time::Instant::now();
            self.mirror(index, handle, false);
            #[cfg(feature = "diagnostics")]
            mirror_counted(one.elapsed().as_micros() as u64);
            mirrored += 1;
        }
        if !seen.is_empty() {
            let mut copied = self.copied.lock().unwrap_or_else(|e| e.into_inner());
            for (index, print) in seen {
                if let Some(last) = copied.get_mut(index as usize) {
                    *last = print;
                }
            }
        }
        (looked, mirrored)
    }

    /// `VICTORY_SYNC_SKIP=1`, once a frame (`frame`): the kept pages (start
    /// and length) the pass did not look at in this pass and that hold a
    /// slot left to a table whose stamp may have run out.
    pub(crate) fn skip_revisits(&self, frame: u64) -> Vec<(usize, usize)> {
        let now = (frame as u32).wrapping_add(1) & !TABLED_READ;
        let mut skip = self.skip.lock().unwrap_or_else(|e| e.into_inner());
        if skip.revisited == frame.wrapping_add(1) {
            return Vec::new();
        }
        skip.revisited = frame.wrapping_add(1);
        let pass = skip.pass;
        skip.pages
            .values()
            .filter(|kept| kept.pass != pass && kept.oldest != 0 && !stamp_lately(kept.oldest, now))
            .map(|kept| (kept.from, kept.bytes.len()))
            .collect()
    }

    /// Makes host slot `index` from the record at `handle` if it is still
    /// the one with `key`, whose texture's upload is in the queue now
    /// (`crate::heap_worker`). The slot's place in the queue of textures
    /// picked by index was settled when that upload was recorded, and stays
    /// as it is. False if the title wrote the slot again.
    pub(crate) fn publish(&self, index: u32, handle: u64, key: u64) -> bool {
        // SAFETY: the handle is a descriptor slot in title memory.
        let [tag, i, generation] = unsafe { (handle as *const [u32; 3]).read_unaligned() };
        if tag != VIEW_TAG || u64::from(generation) << 32 | u64::from(i) != key {
            return false;
        }
        // The worker calls this as the upload list is submitted, before
        // that list has run. With the switch the real descriptor waits
        // until the submission finishes ([`texture_slots_flip`]).
        if show_after() && !self.texture_slot_made_from(index, handle) && self.hold_until_upload(index, handle, key)
        {
            let wave = SHOW_WAVE.with(|wave_id| wave_id.get());
            push_flip(std::ptr::from_ref(self) as usize, index, handle, key, u64::MAX, wave);
            return true;
        }
        PUBLISHING.set(true);
        let shown = self.mirror(index, handle, true).is_some();
        PUBLISHING.set(false);
        shown
    }

    /// Whether host slot `index` shows the placed texture the title's
    /// record at `handle` views, by an earlier view of it.
    ///
    /// avatarmanz/VIctory-7900XTX `texture_slot_shows_other` (cool_fox has
    /// the same check). Another view of the same placed texture is left
    /// in the slot until [`texture_slots_flip`]; a different texture is not.
    pub(crate) fn texture_slot_shows_other(&self, index: u32, handle: u64) -> bool {
        let key = record_key(handle);
        let made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        let Some(&shown) = made.get(index as usize) else {
            return false;
        };
        if key == 0 || shown == 0 || shown == key {
            return false;
        }
        let view = |key: u64| view_at(key as u32, (key >> 32) as u32);
        matches!((view(shown), view(key)), (Some(a), Some(b)) if same_placed_texture(&a, &b))
    }

    /// Show-after flips for this heap whose upload was submitted and has
    /// not finished. Worker lists not yet taken (`after == u64::MAX`) are
    /// not included: the bake runs those itself.
    pub(crate) fn bake_flips_in_flight(&self) -> bool {
        if !show_after() || self.sampler {
            return false;
        }
        let finished = crate::host::submissions().1;
        let own = std::ptr::from_ref(self) as usize;
        let flips = FLIPS.lock().unwrap_or_else(|e| e.into_inner());
        flips.iter().any(|flip| flip.heap == own && flip.after != u64::MAX && flip.after > finished)
    }

    /// Whether a decoration bake should settle in-flight GPU work before
    /// real descriptors replace show-after stand-ins.
    ///
    /// codec-d/cool_fox `HostHeap::needs_gpu_settle_for_bake`: open-list
    /// holds on this heap, or a submitted flip still past the finished
    /// submission. This tree has no `RESHOWN_AFTER` queue (level remakes
    /// stay on [`RESHOWN`], deferred only by `VICTORY_VIEWS_REMADE_QUIET`).
    /// Worker publishes still at `after == u64::MAX` stay out, as in
    /// [`HostHeap::bake_flips_in_flight`]: the bake runs those lists itself.
    pub(crate) fn needs_gpu_settle_for_bake(&self) -> bool {
        if !show_after() || self.sampler {
            return false;
        }
        let own = std::ptr::from_ref(self) as usize;
        if PENDING_LIST_COUNT.load(std::sync::atomic::Ordering::Acquire) > 0 {
            let pending = PENDING_LIST_FLIPS.lock().unwrap_or_else(|e| e.into_inner());
            if pending.iter().any(|item| item.flip.heap == own) {
                return true;
            }
        }
        self.bake_flips_in_flight()
    }

    /// Pending show-after holds on open lists for this heap.
    pub(crate) fn take_pending_list_flips(&self) -> Vec<PendingListFlip> {
        if PENDING_LIST_COUNT.load(std::sync::atomic::Ordering::Acquire) == 0 {
            return Vec::new();
        }
        let own = std::ptr::from_ref(self) as usize;
        let mut pending = PENDING_LIST_FLIPS.lock().unwrap_or_else(|e| e.into_inner());
        let (mine, rest): (Vec<PendingListFlip>, Vec<PendingListFlip>) =
            pending.drain(..).partition(|item| item.flip.heap == own);
        *pending = rest;
        PENDING_LIST_COUNT.store(pending.len(), std::sync::atomic::Ordering::Release);
        mine
    }

    /// Puts back a hold [`HostHeap::take_pending_list_flips`] could not copy.
    pub(crate) fn restore_pending_list_flip(&self, item: PendingListFlip) {
        let mut pending = PENDING_LIST_FLIPS.lock().unwrap_or_else(|e| e.into_inner());
        pending.push(item);
        PENDING_LIST_COUNT.store(pending.len(), std::sync::atomic::Ordering::Release);
    }

    /// Whether title slot `handle` still holds record `key`.
    pub(crate) fn slot_still_at(&self, handle: u64, key: u64) -> bool {
        let _ = self;
        key != 0 && record_key(handle) == key
    }

    /// The view and record key for a synchronous bake upload. Does not write
    /// the host descriptor; [`HostHeap::publish_uploaded_slot`] does that
    /// after the copy's fence, through the same path as [`HostHeap::texture_slots_flip`].
    pub(crate) fn prepare_bake_slot(&self, index: u32, handle: u64) -> Option<(View, u64)> {
        if index >= self.count {
            return None;
        }
        let key = record_key(handle);
        let view = (key != 0).then(|| view_at(key as u32, (key >> 32) as u32)).flatten()?;
        Some((view, key))
    }

    /// Writes the real descriptor after a bake upload has finished on the GPU.
    /// [`note_buffer`] runs under `PUBLISHING`, so the d16 stride word moves
    /// with the view and the slot is not put back on the texture queue.
    pub(crate) fn publish_uploaded_slot(&self, index: u32, handle: u64, key: u64) -> bool {
        if self.sampler || index >= self.count || key == 0 {
            return false;
        }
        let flip = Flip {
            after: 0,
            heap: std::ptr::from_ref(self) as usize,
            index,
            handle,
            key,
            wave: 0,
            since: crate::frame::current(),
        };
        matches!(self.apply_flip(&flip), Applied::Shown | Applied::Already)
    }

    /// Slot `index` shows nothing of the texture at `handle`, or another
    /// texture, until the list that uploads it has finished: the neutral
    /// stand-in meanwhile ([`show_after`]). A slot that already shows
    /// another view of the same placed texture keeps that view.
    pub(crate) fn texture_slot_show_after(
        &self,
        list: &crate::host::HostList,
        index: u32,
        handle: u64,
    ) {
        if !show_after() {
            return;
        }
        let key = record_key(handle);
        if !self.hold_until_upload(index, handle, key) {
            let _ = self.mirror(index, handle, true);
            return;
        }
        let heap = std::ptr::from_ref(self) as usize;
        // codec-d/cool_fox pending-list flips, only while bake uploads are
        // on. Off, the closure below is the whole show-after queue.
        if crate::draw::bake_upload() {
            defer_tracked_show_after(list, heap, index, handle, key);
            return;
        }
        list.defer_host(move || {
            let after = crate::host::submissions().0;
            push_flip(heap, index, handle, key, after, 0);
        });
    }

    /// Writes the real descriptor for slots whose upload submission has
    /// finished. Returns how many were written. [`note_buffer`] runs here,
    /// with the descriptor, so [`SLOT_VIEWS`] and the d16 stride word move
    /// with the view and not while the upload is still in flight.
    pub(crate) fn texture_slots_flip(&self) -> usize {
        use std::sync::atomic::Ordering::Relaxed;
        if !show_after() || self.sampler {
            return 0;
        }
        let finished = crate::host::submissions().1;
        let own = std::ptr::from_ref(self) as usize;
        let ready: Vec<Flip> = {
            let mut flips = FLIPS.lock().unwrap_or_else(|e| e.into_inner());
            if flips.is_empty() {
                return 0;
            }
            let mut ready = Vec::new();
            let mut wait = Vec::new();
            for flip in flips.drain(..) {
                if flip.heap == own && flip.after != u64::MAX && flip.after <= finished {
                    ready.push(flip);
                } else {
                    wait.push(flip);
                }
            }
            *flips = wait;
            ready
        };
        let mut flipped = 0usize;
        for flip in ready {
            match self.apply_flip(&flip) {
                Applied::Shown => {
                    let frames = crate::frame::current().saturating_sub(flip.since);
                    let n = LATE[0].fetch_add(1, Relaxed) + 1;
                    let all = LATE[1].fetch_add(frames, Relaxed) + frames;
                    let most = LATE[2].fetch_max(frames, Relaxed).max(frames);
                    if n == 1 || n.is_multiple_of(5000) {
                        tracing::info!(
                            "slots shown after their texture's upload (VICTORY_SHOW_AFTER=1), since the start: {n}, {:.2} frames after they were asked for, the longest {most}; the neutral texture meanwhile in {}; {} not shown any more by then",
                            all as f64 / n as f64,
                            LATE[3].load(Relaxed),
                            LATE[4].load(Relaxed)
                        );
                    }
                    flipped += 1;
                }
                Applied::Already => {}
                Applied::Dropped => {
                    LATE[4].fetch_add(1, Relaxed);
                    FLIPPED[1].fetch_add(1, Relaxed);
                }
            }
        }
        FLIPPED[0].fetch_add(flipped as u64, Relaxed);
        flipped
    }

    /// False when the caller should publish at once: the slot already
    /// shows `key`, or the record is not a texture view.
    fn hold_until_upload(&self, index: u32, handle: u64, key: u64) -> bool {
        if self.sampler || index >= self.count || key == 0 {
            return false;
        }
        let Some(view) = view_at(key as u32, (key >> 32) as u32) else {
            return false;
        };
        if !is_texture_view(&view) {
            return false;
        }
        if self.texture_slot_shows_other(index, handle) {
            return true;
        }
        // Before `made`'s lock: the first neutral texture submits a copy.
        let stand_in = neutral();
        let mut made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        let shown = made.get(index as usize).copied().unwrap_or(0);
        if shown == key {
            return false;
        }
        if let Some(slot) = made.get_mut(index as usize) {
            *slot = 0;
        }
        if let Some(now) = self.made_now.get(index as usize) {
            now.store(0, std::sync::atomic::Ordering::Release);
        }
        let kept = stand_in.and_then(|texture| neutral_for(&view, self.cpu(index), texture));
        if kept.is_none() {
            null_for(&view, self.cpu(index));
        }
        let wrote = kept.is_some();
        self.keep(index, kept);
        LATE[3].fetch_add(u64::from(wrote), std::sync::atomic::Ordering::Relaxed);
        true
    }

    /// The real descriptor, the stride word and the view-address table,
    /// once the upload submission has finished. `made` is not held by the
    /// caller.
    fn apply_flip(&self, flip: &Flip) -> Applied {
        use std::sync::atomic::Ordering::Release;
        let mut made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        let Some(&shown) = made.get(flip.index as usize) else {
            return Applied::Dropped;
        };
        if shown == flip.key {
            return Applied::Already;
        }
        if flip.key == 0 || record_key(flip.handle) != flip.key {
            return Applied::Dropped;
        }
        let Some(view) = view_at(flip.key as u32, (flip.key >> 32) as u32) else {
            return Applied::Dropped;
        };
        if let View::Placed(false, resource, desc) = &view {
            let address = u64::from(desc[10]) | u64::from(desc[11]) << 32;
            let len = crate::resource::placed_bytes(resource).unwrap_or(1);
            if crate::texture::mapped_bytes(address as *const u8, len as usize) == 0 {
                return Applied::Dropped;
            }
        }
        // As [`HostHeap::publish`]: do not put the slot back on the
        // texture queue. The pass that uploaded it already retired it.
        PUBLISHING.set(true);
        let stale = self.note_buffer(flip.index, Some(&view), true);
        PUBLISHING.set(false);
        let mut stale_forgotten = Vec::new();
        for slot in stale {
            if slot != flip.index && !self.stale_kept(&mut made, slot) {
                self.unmake(&mut made, slot);
                stale_forgotten.push(slot);
            }
        }
        if let Some(now) = self.made_now.get(flip.index as usize) {
            now.store(0, Release);
        }
        let kept = make(&view, self.cpu(flip.index));
        if kept.is_none() && !self.sampler {
            null_for(&view, self.cpu(flip.index));
        }
        if let Some(slot) = made.get_mut(flip.index as usize) {
            *slot = flip.key;
        }
        self.keep(flip.index, kept.flatten());
        if let Some(now) = self.made_now.get(flip.index as usize) {
            now.store(flip.key, Release);
        }
        drop(made);
        for slot in stale_forgotten {
            self.forget_copied(slot);
        }
        Applied::Shown
    }

    /// Makes host slot `index` from the record the title has at `handle`
    /// if it changed since, and returns the view recorded there. Buffer
    /// views are made only for draws (`for_draw`), which also copy their
    /// data: a host copy of a buffer is made on first use.
    pub(crate) fn mirror(&self, index: u32, handle: u64, for_draw: bool) -> Option<View> {
        if index >= self.count {
            // Diagnostic (NVIDIA heap cap): the highest title slot past the
            // host heap seen so far.
            static HIGHEST: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            if HIGHEST.fetch_max(index, std::sync::atomic::Ordering::Relaxed) < index {
                tracing::warn!(
                    index,
                    count = self.count,
                    for_draw,
                    "title slot past the host heap"
                );
            }
            return None;
        }
        // SAFETY: the handle is a descriptor slot in title memory.
        let [tag, i, generation] = unsafe { (handle as *const [u32; 3]).read_unaligned() };
        // Generations start at 1, so a made slot's key is never 0.
        let key = u64::from(generation) << 32 | u64::from(i);
        if let Some(view) = self.made_already(index, [tag, i, generation]) {
            #[cfg(feature = "diagnostics")]
            mirror_how(MIRROR_FAST);
            return Some(view);
        }
        // Made from this record already ([`heap_locks`]): what the lock
        // would find, without it. (The view is looked up first, as under
        // the lock: a record whose view is gone is not served here.)
        if tag == VIEW_TAG
            && heap_locks()
            && self.made_now[index as usize].load(std::sync::atomic::Ordering::Acquire) == key
            && let Some(view) = view_at(i, generation)
        {
            #[cfg(feature = "diagnostics")]
            mirror_how(MIRROR_FAST);
            return Some(view);
        }
        let mut made = locked(&self.made, 4);
        #[cfg(feature = "diagnostics")]
        let held = Held::start(for_draw);
        let view = (tag == VIEW_TAG).then(|| view_at(i, generation)).flatten();
        let Some(view) = view else {
            // Not a view of ours (never written, or of a resource the
            // title released): nothing to read.
            #[cfg(feature = "diagnostics")]
            mirror_how(MIRROR_NOT_VIEW);
            if made[index as usize] != 0 {
                #[cfg(feature = "diagnostics")]
                held.slot_changed();
                made[index as usize] = 0;
                self.made_now[index as usize].store(0, std::sync::atomic::Ordering::Release);
                self.make_null(index);
                let _ = self.note_buffer(index, None, false);
            } else if for_draw {
                // Left for later and stale since: out of the sets and the stride table.
                let _ = self.note_buffer(index, None, false);
            }
            return None;
        };
        if made[index as usize] != key {
            #[cfg(feature = "diagnostics")]
            held.slot_changed();
            // Being made again: not "made" to a reader without the lock
            // until it is (the store after `keep` below).
            self.made_now[index as usize].store(0, std::sync::atomic::Ordering::Release);
            // Views of other textures in the memory this one describes
            // are stale: their host slots read nothing from here on, and
            // let go of the host copies they held.
            #[cfg(feature = "diagnostics")]
            let noting = std::time::Instant::now();
            let mut stale_forgotten = Vec::new();
            for stale in self.note_buffer(index, Some(&view), for_draw) {
                if stale != index && !self.stale_kept(&mut made, stale) {
                    self.unmake(&mut made, stale);
                    stale_forgotten.push(stale);
                }
            }
            #[cfg(feature = "diagnostics")]
            if mirror_timing() {
                MIRROR_US[0].fetch_add(noting.elapsed().as_micros() as u64, std::sync::atomic::Ordering::Relaxed);
            }
            // A view of a texture object that has no host copy yet waits
            // for it, as buffer views wait for a draw: the slot is made
            // when the texture is first used (`super::make_waiting`), or
            // here when a draw reads the slot through a table.
            let waiting = if for_draw { None } else { view.waiting_texture() };
            if let Some(texture) = waiting {
                super::wait_for(texture, handle);
            }
            let later = !for_draw && (view.is_buffer() || waiting.is_some());
            // Another view of the placed texture the slot shows already (a
            // title that streams a texture in writes its view again with
            // more mips each time some arrive): the slot goes on showing
            // the old view until a draw or the texture pass makes the new
            // one and uploads what it shows. Made null here, the texture
            // read as nothing for as long as it waited in the queue, every
            // time it got sharper.
            if later
                && keep_views()
                && view_at(made[index as usize] as u32, (made[index as usize] >> 32) as u32)
                    .is_some_and(|old| same_placed_texture(&old, &view))
            {
                KEPT_VIEWS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                #[cfg(feature = "diagnostics")]
                mirror_how(MIRROR_KEPT);
                // The slot goes on showing what it was made from.
                self.made_now[index as usize].store(made[index as usize], std::sync::atomic::Ordering::Release);
                drop(made);
                for stale in stale_forgotten {
                    self.forget_copied(stale);
                }
                return Some(view);
            }
            made[index as usize] = if later { 0 } else { key };
            #[cfg(feature = "diagnostics")]
            mirror_how(if later { MIRROR_LATER } else { MIRROR_MADE });
            #[cfg(feature = "diagnostics")]
            let creating = std::time::Instant::now();
            let kept = if later {
                None
            } else {
                make(&view, self.cpu(index))
            };
            if kept.is_none() && !self.sampler {
                null_for(&view, self.cpu(index));
            }
            #[cfg(feature = "diagnostics")]
            let keeping = std::time::Instant::now();
            self.keep(index, kept.flatten());
            #[cfg(feature = "diagnostics")]
            if mirror_timing() {
                use std::sync::atomic::Ordering::Relaxed;
                MIRROR_US[1].fetch_add((keeping - creating).as_micros() as u64, Relaxed);
                MIRROR_US[2].fetch_add(keeping.elapsed().as_micros() as u64, Relaxed);
            }
            // After the slot is made and kept: a reader without the lock
            // takes the record as made only once it is.
            self.made_now[index as usize].store(made[index as usize], std::sync::atomic::Ordering::Release);
            drop(made);
            for stale in stale_forgotten {
                self.forget_copied(stale);
            }
            #[cfg(feature = "diagnostics")]
            mirror_how(MIRROR_SAME);
            return Some(view);
        }
        #[cfg(feature = "diagnostics")]
        mirror_how(MIRROR_SAME);
        Some(view)
    }

    /// Whether slot `index` is backed by a made host descriptor (tests).
    #[cfg(test)]
    pub(crate) fn made(&self, index: u32) -> bool {
        self.made
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(index as usize)
            .is_some_and(|&key| key != 0)
    }

    /// Whether host slot `index` shows `buffer`; `None` if it shows no
    /// resource (diagnostics: a buffer view's slot must show the host copy
    /// that is brought up to date for it).
    #[cfg(feature = "diagnostics")]
    pub(crate) fn shows(&self, index: u32, buffer: &ID3D12Resource) -> Option<bool> {
        let kept = self.kept[(index % KEPT_PIECES) as usize].lock().unwrap_or_else(|e| e.into_inner());
        let shown = kept.get((index / KEPT_PIECES) as usize)?.as_ref()?;
        Some(windows::core::Interface::as_raw(shown) == windows::core::Interface::as_raw(buffer))
    }

    /// What the queue of textures picked by index knows of title slot
    /// `index` at `frame`, in a few words (diagnostics).
    #[cfg(feature = "diagnostics")]
    pub(crate) fn texture_slot_state(&self, index: u32, frame: u64) -> String {
        let textures = self.textures.lock().unwrap_or_else(|e| e.into_inner());
        match textures.slots.get(&index) {
            None => "not queued".into(),
            Some(w) => format!(
                "queued due={} written@{} looks={} part_mapped={} recheck={}",
                if w.due <= frame { "now".to_string() } else { format!("@{}", w.due) },
                w.written,
                w.looks,
                w.mapped,
                w.checked.2 != 0
            ),
        }
    }

    /// For the log, at most every five seconds (diagnostics): the title
    /// slots that hold a placed texture view shaders may pick by index (not
    /// a table's lately), by what their host slot shows now. A count each:
    /// slots; shown with a host copy that has its contents; shown with a
    /// host copy made level by level that has no level with tiles (reads
    /// zeros); made from the record but null (the host could not make it);
    /// null and held for room; null and waiting for their memory to be
    /// mapped; null and in the queue otherwise (due, or looked at later);
    /// null and in no queue (made stale, or let go and not asked again); of
    /// the last, those whose memory's first page is mapped now (every 16th
    /// asked, times 16). The black of a surface is one of the null or zero
    /// classes; which one is what this line tells, for the heap as a whole.
    #[cfg(feature = "diagnostics")]
    pub(crate) fn placed_slot_census(&self) {
        use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
        static LAST: AtomicU64 = AtomicU64::new(0);
        let now = crate::host::now_ms();
        let last = LAST.load(Relaxed);
        if self.sampler || now.saturating_sub(last) < 5_000 || LAST.swap(now, Relaxed) != last {
            return;
        }
        let began = std::time::Instant::now();
        // (slot, start of its texture's memory), taken under the spans' lock alone.
        let slots: Vec<(u32, u64)> = {
            let placed = self.placed.lock().unwrap_or_else(|e| e.into_inner());
            placed.by_slot.iter().map(|(&slot, &start)| (slot, start)).collect()
        };
        // The keys, then the queue, each under its own lock alone.
        let keys: Vec<u64> = {
            let made = self.made.lock().unwrap_or_else(|e| e.into_inner());
            slots.iter().map(|&(slot, _)| made.get(slot as usize).copied().unwrap_or(0)).collect()
        };
        // 0 not queued, 1 held, 2 waiting for memory, 3 other.
        let queued: Vec<u8> = {
            let textures = self.textures.lock().unwrap_or_else(|e| e.into_inner());
            slots
                .iter()
                .map(|&(slot, _)| match textures.slots.get(&slot) {
                    None => 0,
                    Some(_) if textures.held.contains_key(&slot) => 1,
                    Some(w) if w.looks > 0 && w.mapped == 0 && w.checked.2 == 0 => 2,
                    Some(_) => 3,
                })
                .collect()
        };
        let mut c = [0u64; 10];
        let mut forgotten = 0u64;
        for (i, &(slot, start)) in slots.iter().enumerate() {
            c[0] += 1;
            let key = keys[i];
            let shows = key != 0
                && self.kept[(slot % KEPT_PIECES) as usize]
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .get((slot / KEPT_PIECES) as usize)
                    .is_some_and(Option::is_some);
            if shows {
                // Made level by level with no level shown: zeros.
                let blank = view_at(key as u32, (key >> 32) as u32)
                    .and_then(|view| match view {
                        View::Placed(false, resource, desc) => crate::resource::texture_at_made(
                            u64::from(desc[10]) | u64::from(desc[11]) << 32,
                            &resource,
                        ),
                        View::Shader(texture, _) => Some(texture as crate::object::This),
                        _ => None,
                    })
                    // The levels judged the title's at its last upload, if it
                    // shows none (0 also if never uploaded).
                    .and_then(|texture| {
                        let on_demand = crate::resource::host_tiled(texture)?;
                        let tiled = on_demand.tiled()?;
                        tiled.first_shown().is_none().then(|| tiled.held_now())
                    });
                match blank {
                    None => c[1] += 1,
                    Some(0) => {
                        c[2] += 1;
                        c[9] += 1;
                    }
                    Some(_) => c[2] += 1,
                }
                continue;
            }
            if key != 0 {
                c[3] += 1;
                continue;
            }
            match queued[i] {
                1 => c[4] += 1,
                2 => c[5] += 1,
                3 => c[6] += 1,
                _ => {
                    c[7] += 1;
                    forgotten += 1;
                    if forgotten.is_multiple_of(16) && crate::texture::committed(start as *const u8, 1) {
                        c[8] += 16;
                    }
                }
            }
        }
        tracing::info!(
            "placed texture slots picked by index, by what the host slot shows: {} slots; {} shown with their contents; \
             {} shown from a copy made level by level that has no level with tiles (reads zeros); {} made but null (the host \
             could not make the view); null: {} held for room, {} waiting for their memory, {} in the queue otherwise, {} in no \
             queue (about {} of those with their first page mapped now); the census took {} ms; placed views the host could \
             not make since the start: {} shader views, {} unordered; of the slots that read zeros, {} show a copy with no \
             level judged the title's at its last upload (never uploaded, or nothing held: no room is asked for those);              asked again since the start (VICTORY_REASK_BLANK): {} shown with no level held, {} null in no queue",
            c[0],
            c[1],
            c[2],
            c[3],
            c[4],
            c[5],
            c[6],
            c[7],
            c[8],
            began.elapsed().as_millis(),
            PLACED_NOT_MADE[0].load(Relaxed),
            PLACED_NOT_MADE[1].load(Relaxed),
            c[9],
            REASKED[0].load(Relaxed),
            REASKED[1].load(Relaxed),
        );
    }

    /// The view host slot `index` was made from, in a few words, with the
    /// title and host addresses of a buffer view (diagnostics). "null" for
    /// a slot never made or left null.
    #[cfg(feature = "diagnostics")]
    pub(crate) fn describe_slot(&self, index: u32) -> Option<String> {
        let key = *self.made.lock().unwrap_or_else(|e| e.into_inner()).get(index as usize)?;
        if key == 0 {
            return Some("null".into());
        }
        let view = view_at(key as u32, (key >> 32) as u32)?;
        let mut text: String = format!("{view:?}").chars().take(120).collect();
        if let Some((address, len)) = buffer_range(&view) {
            let host = crate::shadow::find(address, len.max(1)).map(|s| s.gpu(address));
            text.push_str(&format!(" title {address:#x}+{len:#x} host {host:#x?}"));
        }
        Some(text)
    }
}

/// Logs `what` the first time it happens.
macro_rules! once {
    ($($arg:tt)*) => {{
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| tracing::warn!($($arg)*));
    }};
}

/// A view description from its words, with the format as the host has it.
fn srv_desc(words: &[u32; 10]) -> D3D12_SHADER_RESOURCE_VIEW_DESC {
    let mut words = *words;
    words[0] = crate::resource::pc_format(words[0]);
    // SAFETY: 40 bytes in the host's layout.
    unsafe {
        std::ptr::from_ref(&words)
            .cast::<D3D12_SHADER_RESOURCE_VIEW_DESC>()
            .read_unaligned()
    }
}

/// The unsigned integer format with the layout of a 16-bit float or
/// signed integer format (one, two or four channels), if `format` is one.
pub(crate) fn half_format(format: u32) -> Option<u32> {
    match format {
        // R16G16B16A16_FLOAT and _SINT: R16G16B16A16_UINT.
        10 | 14 => Some(12),
        // R16G16_FLOAT and _SINT: R16G16_UINT.
        34 | 38 => Some(36),
        // R16_FLOAT and _SINT: R16_UINT.
        54 | 59 => Some(57),
        _ => None,
    }
}

/// `view` as a shader is shown it where it moves a buffer's 16-bit
/// channels as unsigned integers
/// (`victory_shader::emit::HostShader::half_views`): a buffer view in a
/// 16-bit float or signed format, in the unsigned format of the same
/// layout, through which every 16-bit pattern is read and stored as it
/// is. `None` for every other view: the title's own serves (an unsigned
/// one already carries the bits; a texture can only be viewed in the
/// formats it was made for).
pub(crate) fn half_view(view: &View) -> Option<View> {
    // Buffer views: dimension 1 in the title's description of either kind.
    const BUFFER: u32 = 1;
    match view {
        View::Shader(resource, Some(desc)) if desc[1] == BUFFER => {
            let mut desc = *desc;
            desc[0] = half_format(desc[0])?;
            Some(View::Shader(*resource, Some(desc)))
        }
        View::Unordered(resource, counter, Some(desc)) if desc[1] == BUFFER => {
            let mut desc = *desc;
            desc[0] = half_format(desc[0])?;
            Some(View::Unordered(*resource, *counter, Some(desc)))
        }
        View::Placed(unordered, resource, desc) if resource[0] == BUFFER && desc[1] == BUFFER => {
            let mut desc = *desc;
            desc[0] = half_format(desc[0])?;
            Some(View::Placed(*unordered, *resource, desc))
        }
        _ => None,
    }
}

/// The format of `view`, a buffer view through which a shader moves
/// 16-bit channels as unsigned integers
/// (`victory_shader::emit::HostShader::half_views`), if those integers
/// are not what the console gives: a format of wider channels, a
/// normalised one or a signed 8-bit one, whose values the console converts
/// to and from halves. `None` for the formats the integers serve exactly
/// (16 bits a channel of any kind, through [`half_view`] where needed, and
/// unsigned channels of fewer bits; the title's are 16-bit unsigned) and
/// for any other view.
pub(crate) fn half_inexact(view: &View) -> Option<u32> {
    // Buffer views: dimension 1 in the title's description of either kind.
    const BUFFER: u32 = 1;
    // R16G16B16A16, R16G16 and R16 (float, unsigned, signed), then
    // R10G10B10A2, R8G8B8A8, R8G8 and R8 unsigned.
    const EXACT: [u32; 13] = [10, 12, 14, 34, 36, 38, 54, 57, 59, 25, 30, 50, 62];
    let format = match view {
        View::Shader(_, Some(desc)) | View::Unordered(_, _, Some(desc)) if desc[1] == BUFFER => {
            desc[0]
        }
        View::Placed(_, resource, desc) if resource[0] == BUFFER && desc[1] == BUFFER => desc[0],
        _ => return None,
    };
    (!EXACT.contains(&format)).then_some(format)
}

fn uav_desc(words: &[u32; 10]) -> D3D12_UNORDERED_ACCESS_VIEW_DESC {
    let mut words = *words;
    words[0] = crate::resource::pc_format(words[0]);
    // SAFETY: 40 bytes in the host's layout.
    unsafe {
        std::ptr::from_ref(&words)
            .cast::<D3D12_UNORDERED_ACCESS_VIEW_DESC>()
            .read_unaligned()
    }
}

/// The format the host makes a typed buffer view in. Translated shaders
/// declare every typed buffer load and store as 32-bit float
/// (`victory_shader` `emit/lower.rs`), and a view in a 32-bit integer format
/// converts between float and integer values on the way: a store of an
/// integer's bits as a float is written as the integer the float rounds to
/// (zero for most of them), where the console moves the bits. The float
/// format of the same width moves them unchanged, and matches what the
/// shader declares. (The meshlet culling programs append packed meshlet
/// numbers to an `R32_UINT` list this way.)
fn bit_exact_format(format: DXGI_FORMAT) -> DXGI_FORMAT {
    match format {
        DXGI_FORMAT_R32G32B32A32_UINT | DXGI_FORMAT_R32G32B32A32_SINT => {
            DXGI_FORMAT_R32G32B32A32_FLOAT
        }
        DXGI_FORMAT_R32G32B32_UINT | DXGI_FORMAT_R32G32B32_SINT => DXGI_FORMAT_R32G32B32_FLOAT,
        DXGI_FORMAT_R32G32_UINT | DXGI_FORMAT_R32G32_SINT => DXGI_FORMAT_R32G32_FLOAT,
        DXGI_FORMAT_R32_UINT | DXGI_FORMAT_R32_SINT => DXGI_FORMAT_R32_FLOAT,
        other => other,
    }
}

/// A buffer view of title memory at `address` on its host copy: the first
/// element moves by the copy's offset.
/// Bytes per element of a buffer view.
fn element_size(desc: &D3D12_SHADER_RESOURCE_VIEW_DESC) -> u64 {
    // SAFETY: a buffer view's union member.
    let buffer = unsafe { desc.Anonymous.Buffer };
    if buffer.StructureByteStride > 0 {
        u64::from(buffer.StructureByteStride)
    } else if buffer.Flags.0 & D3D12_BUFFER_SRV_FLAG_RAW.0 != 0 {
        4
    } else {
        crate::resource::element(desc.Format.0 as u32).map_or(0, |(bytes, _)| bytes)
    }
}

/// The title memory a buffer shader or unordered access view reads: its
/// address and length.
pub(crate) fn buffer_range(view: &View) -> Option<(u64, u64)> {
    let (base, words): (u64, &[u32; 10]) = match view {
        View::Shader(r, Some(desc)) => (
            crate::resource::buffer_bytes(*r as crate::object::This)?.0 as u64,
            desc,
        ),
        View::Placed(false, resource, desc) if resource[0] == 1 => (
            u64::from(desc[10]) | u64::from(desc[11]) << 32,
            desc[..10].try_into().ok()?,
        ),
        View::Unordered(r, _, Some(desc)) => {
            let base = crate::resource::buffer_bytes(*r as crate::object::This)?.0 as u64;
            return unordered_range(base, desc);
        }
        View::Placed(true, resource, desc) if resource[0] == 1 => {
            let base = u64::from(desc[10]) | u64::from(desc[11]) << 32;
            return unordered_range(base, desc[..10].try_into().ok()?);
        }
        _ => return None,
    };
    let desc = srv_desc(words);
    let element = element_size(&desc);
    // SAFETY: a buffer view's union member.
    let buffer = unsafe { desc.Anonymous.Buffer };
    Some((
        base + buffer.FirstElement * element,
        u64::from(buffer.NumElements) * element,
    ))
}

/// The title memory the host slot of buffer view `view` is made on
/// (address, bytes): the whole buffer the view is of, which is what
/// [`make`] finds the host copy by. [`buffer_range`] is the part of it the
/// view reads.
pub(crate) fn buffer_extent(view: &View) -> Option<(u64, u64)> {
    match view {
        View::Shader(r, Some(_)) | View::Unordered(r, _, Some(_)) => {
            let (data, len) = crate::resource::buffer_bytes(*r as crate::object::This)?;
            Some((data as u64, len))
        }
        View::Placed(_, resource, desc) if resource[0] == 1 => Some((
            u64::from(desc[10]) | u64::from(desc[11]) << 32,
            u64::from(resource[4]) | u64::from(resource[5]) << 32,
        )),
        _ => None,
    }
}

/// Whether a buffer view is brought up to date in the host copy its slot
/// shows ([`buffer_copy`]). On by default; `VICTORY_VIEW_EXTENT=0` looks the
/// copy up by the view's range alone, as before.
fn view_extent() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_VIEW_EXTENT").is_none_or(|v| v != "0"))
}

/// The host copy buffer view `view` reads, and the title range (address,
/// bytes) it reads there; `None` for other views and empty ranges.
///
/// The copy is the one the view's slot shows: [`make`] finds it by the
/// whole buffer the view is of ([`buffer_extent`]). Looked up by the range
/// the view reads, as it was, the copy is another one wherever the two
/// lookups differ: for memory outside buffer objects, a view of a part of a
/// buffer that crosses a window line (the buffer's window is two cells, the
/// part's one), and for buffer objects, a part that also lies in a smaller
/// buffer object. The slot then showed a copy nothing brought up to date,
/// and what shaders wrote through it was looked for in the other copy.
pub(crate) fn buffer_copy(view: &View) -> Option<(std::sync::Arc<crate::shadow::Shadow>, u64, u64)> {
    let (address, len) = buffer_range(view)?;
    if len == 0 {
        return None;
    }
    // A view off its buffer's elements is made on a copy of its own bytes
    // (`own_bytes`): the same question `buffer_srv` and `buffer_uav` ask,
    // of the copy they find, so that the copy brought up to date is the
    // one the slot shows.
    if let Some((base, width)) = buffer_extent(view)
        && let Some((first, count, element, stride, unknown)) = buffer_fields(view)
        && let Some(whole) = crate::shadow::find(base, width)
        && let Some((start, bytes)) = own_bytes(whole.offset(base), base, first, count, element, stride, unknown)
        && let Some(own) = crate::shadow::exact(start, bytes)
    {
        return Some((own, start, bytes));
    }
    if view_extent()
        && let Some((base, width)) = buffer_extent(view)
        // (The console is lax: a view may begin past its buffer's end.)
        && address >= base
        && address - base < width.max(1)
        && let Some(shadow) = crate::shadow::find(base, width)
    {
        return Some((shadow, address, len));
    }
    crate::shadow::find(address, len).map(|shadow| (shadow, address, len))
}

/// [`buffer_range`] of an unordered access view of memory at `base`.
fn unordered_range(base: u64, words: &[u32; 10]) -> Option<(u64, u64)> {
    let desc = uav_desc(words);
    // SAFETY: a buffer view's union member.
    let buffer = unsafe { desc.Anonymous.Buffer };
    let element = if buffer.StructureByteStride > 0 {
        u64::from(buffer.StructureByteStride)
    } else if buffer.Flags.0 & D3D12_BUFFER_UAV_FLAG_RAW.0 != 0 {
        4
    } else {
        crate::resource::element(desc.Format.0 as u32)?.0
    };
    Some((
        base + buffer.FirstElement * element,
        u64::from(buffer.NumElements) * element,
    ))
}

/// The host resource a slot made by [`make`] views, if any.
type Kept = Option<ID3D12Resource>;

/// Whether the pass over records copied in as bytes also mirrors slots
/// that draws read through tables lately (`VICTORY_HEAP_SYNC_TABLES=1`;
/// off by default: [`HostHeap::mirror_copied`]).
fn sync_tables() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_HEAP_SYNC_TABLES").is_some_and(|v| v == "1"))
}

/// Since the last frame line: slots on changed heap pages that
/// [`HostHeap::mirror_copied`] left to their draws (tables' slots).
pub(crate) static COPIED_TABLED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A record [`HostHeap::mirror_copied_page_skip`] mirrors once the page's
/// walk is done: slot, handle, the record's first words, its fingerprint,
/// and whether it holds nothing in a slot never looked at.
pub(crate) type Due = (u32, u64, [u32; 3], u64, bool);

/// Whether the pass over records copied in as bytes leaves unread the pages
/// and records it would find as they were (`VICTORY_SYNC_SKIP=1`; off by
/// default): [`HostHeap::mirror_copied_page_skip`].
pub(crate) fn sync_skip() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_SYNC_SKIP").is_some_and(|v| v == "1"))
}

/// What [`HostHeap::mirror_copied_page_skip`] did with one page.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Skipped {
    pub(crate) looked: u64,
    pub(crate) mirrored: u64,
    pub(crate) page_skipped: bool,
    pub(crate) unchanged: u64,
    pub(crate) deferred: u64,
}

/// Since the last frame line (`VICTORY_SYNC_SKIP=1`): pages skipped whole,
/// records left unread as settled, records left unread as a table's,
/// pages revisited for tables that ran out, slots forgotten and walked
/// again.
pub(crate) static SKIP_COUNTS: [std::sync::atomic::AtomicU64; 5] = [const { std::sync::atomic::AtomicU64::new(0) }; 5];

/// Bytes the [`SkipState`]s of all heaps keep: copies of pages, and a word
/// per slot.
pub(crate) static SKIP_KEPT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// More slots forgotten between two passes than this drops every kept
/// page of the heap: they are read whole again.
const FORGOTTEN_MAX: usize = 1 << 16;

const HELD_SETTLED: u32 = 0;
const HELD_WALK: u32 = u32::MAX;

/// What one heap keeps between passes (`VICTORY_SYNC_SKIP=1`).
#[derive(Default)]
struct SkipState {
    held: Vec<u32>,
    pages: std::collections::HashMap<usize, KeptPage>,
    pass: u64,
    revisited: u64,
}

struct KeptPage {
    from: usize,
    bytes: Box<[u8]>,
    walk: bool,
    oldest: u32,
    pass: u64,
}

impl SkipState {
    fn size(&mut self, count: u32) {
        if self.held.len() < count as usize {
            let more = count as usize - self.held.len();
            self.held.resize(count as usize, HELD_SETTLED);
            SKIP_KEPT.fetch_add((more * std::mem::size_of::<u32>()) as u64, std::sync::atomic::Ordering::Relaxed);
        }
    }

    fn keep(&mut self, key: usize, from: usize, page: &[u8], walk: bool, oldest: u32, pass: u64) {
        use std::sync::atomic::Ordering::Relaxed;
        match self.pages.get_mut(&key) {
            Some(kept) if kept.bytes.len() == page.len() => {
                kept.bytes.copy_from_slice(page);
                (kept.from, kept.walk, kept.oldest, kept.pass) = (from, walk, oldest, pass);
            }
            _ => {
                let bytes: Box<[u8]> = page.into();
                SKIP_KEPT.fetch_add(bytes.len() as u64, Relaxed);
                if let Some(old) = self.pages.insert(key, KeptPage { from, bytes, walk, oldest, pass }) {
                    SKIP_KEPT.fetch_sub(old.bytes.len() as u64, Relaxed);
                }
            }
        }
    }

    fn clear_pages(&mut self) {
        let bytes: usize = self.pages.values().map(|kept| kept.bytes.len()).sum();
        SKIP_KEPT.fetch_sub(bytes as u64, std::sync::atomic::Ordering::Relaxed);
        self.pages.clear();
    }
}

impl Drop for SkipState {
    fn drop(&mut self) {
        self.clear_pages();
        SKIP_KEPT.fetch_sub((self.held.len() * std::mem::size_of::<u32>()) as u64, std::sync::atomic::Ordering::Relaxed);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unchanged {
    Settled,
    Deferred,
    Walk,
}

fn held_unchanged(held: u32, now: u32) -> Unchanged {
    match held {
        HELD_SETTLED => Unchanged::Settled,
        HELD_WALK => Unchanged::Walk,
        stamp if stamp_lately(stamp, now) => Unchanged::Deferred,
        _ => Unchanged::Walk,
    }
}

fn stamp_lately(stamp: u32, now: u32) -> bool {
    stamp != 0 && u64::from(now.wrapping_sub(stamp)) <= TABLED_FRAMES
}

fn deferred_stamp(stamp: u32) -> u32 {
    match stamp & !TABLED_READ {
        0 => HELD_WALK,
        stamp => stamp,
    }
}

fn older_stamp(a: u32, b: u32, now: u32) -> u32 {
    match (a, b) {
        (0, b) => b,
        (a, 0) => a,
        (a, b) if now.wrapping_sub(a) >= now.wrapping_sub(b) => a,
        (_, b) => b,
    }
}

fn page_skips(equal: bool, walk: bool, oldest: u32, now: u32) -> bool {
    equal && !walk && (oldest == 0 || stamp_lately(oldest, now))
}

fn difference(old: &[u8], now: &[u8]) -> Option<(usize, usize)> {
    if old.len() != now.len() {
        return Some((0, now.len()));
    }
    let first = old.iter().zip(now).position(|(a, b)| a != b)?;
    let last = old.iter().zip(now).rposition(|(a, b)| a != b)?;
    Some((first, last + 1))
}

fn record_unchanged(at: usize, len: usize, page_len: usize, diff: Option<(usize, usize)>) -> bool {
    at + len <= page_len && diff.is_none_or(|(first, end)| at + len <= first || at >= end)
}

// What the view-heap pass's "make" does with each record it mirrors
// (`HostHeap::mirror_copied_page`; fps41 round 12), by outcome of
// `HostHeap::mirror`: made already (the lock-free look), not a view of
// ours, the same view as made (under the lock), the old view kept, left
// for later (a buffer or a texture with no host copy: a null view made),
// made (a host view created). Diagnostics only.
#[cfg(feature = "diagnostics")]
const MIRROR_UNSET: usize = 6;
/// Not inside the pass's timed `mirror` (draws and other passes mirror too).
#[cfg(feature = "diagnostics")]
const MIRROR_IDLE: usize = 7;
#[cfg(feature = "diagnostics")]
const MIRROR_FAST: usize = 0;
#[cfg(feature = "diagnostics")]
const MIRROR_NOT_VIEW: usize = 1;
#[cfg(feature = "diagnostics")]
const MIRROR_SAME: usize = 2;
#[cfg(feature = "diagnostics")]
const MIRROR_KEPT: usize = 3;
#[cfg(feature = "diagnostics")]
const MIRROR_LATER: usize = 4;
#[cfg(feature = "diagnostics")]
const MIRROR_MADE: usize = 5;
#[cfg(feature = "diagnostics")]
thread_local! {
    /// The outcome of the `mirror` call being timed on this thread.
    static MIRROR_HOW: std::cell::Cell<usize> = const { std::cell::Cell::new(MIRROR_IDLE) };
}
/// By outcome (the six above and "other"): records, and their microseconds.
#[cfg(feature = "diagnostics")]
pub(crate) static MIRRORED: [std::sync::atomic::AtomicU64; 14] = [const { std::sync::atomic::AtomicU64::new(0) }; 14];
/// Inside `mirror`, summed over the records: the buffer notes and the
/// unmaking of stale slots, creating the view (or the null one), keeping
/// the slot's resource (the old one retired).
#[cfg(feature = "diagnostics")]
pub(crate) static MIRROR_US: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];

#[cfg(feature = "diagnostics")]
fn mirror_how(how: usize) {
    MIRROR_HOW.with(|cell| {
        if cell.get() == MIRROR_UNSET {
            cell.set(how);
        }
    });
}

/// Whether this thread is inside the pass's timed `mirror`.
#[cfg(feature = "diagnostics")]
fn mirror_timing() -> bool {
    MIRROR_HOW.with(|cell| cell.get() != MIRROR_IDLE)
}

#[cfg(feature = "diagnostics")]
fn mirror_counted(us: u64) {
    use std::sync::atomic::Ordering::Relaxed;
    let how = MIRROR_HOW.with(|cell| cell.replace(MIRROR_IDLE)).min(MIRROR_UNSET);
    MIRRORED[how].fetch_add(1, Relaxed);
    MIRRORED[7 + how].fetch_add(us, Relaxed);
}

/// A 64-bit fingerprint of a descriptor record's bytes (16 or 32 of them):
/// equal records give equal prints, and two different records the same
/// print about once in 2^64. Not a hash anyone can attack: the records
/// are our own.
fn record_print(record: &[u8]) -> u64 {
    const K: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut h = K ^ record.len() as u64;
    let mut words = record.chunks_exact(8);
    for word in &mut words {
        let w = u64::from_le_bytes(word.try_into().unwrap_or([0; 8]));
        h = (h ^ w).wrapping_mul(K);
        h ^= h >> 29;
    }
    for &b in words.remainder() {
        h = (h ^ u64::from(b)).wrapping_mul(K);
    }
    h ^ (h >> 32)
}

/// Diagnostics (`crate::draw::tables_line`): two fingerprints of the `n`
/// records of the table at `table`, as `crate::draw::State::tables` reads
/// them (the tag and two words of each 32-byte slot). The first is of the
/// records whole. The second takes a constant buffer view named whole in
/// its record (`super::constant_words`) by its size alone, without its
/// address: two tables with the same second fingerprint differ at most in
/// where their constants are.
#[cfg(feature = "diagnostics")]
pub(crate) fn table_prints(table: u64, n: u32) -> (u64, u64) {
    const K: u64 = 0x9e37_79b9_7f4a_7c15;
    let (mut whole, mut shape) = (K ^ u64::from(n), !K ^ u64::from(n));
    for k in 0..n {
        let at = table + u64::from(k) * 32;
        let [tag, i, generation] = super::record_at(at);
        let mut bytes = [0u8; 12];
        bytes[..4].copy_from_slice(&tag.to_le_bytes());
        bytes[4..8].copy_from_slice(&i.to_le_bytes());
        bytes[8..].copy_from_slice(&generation.to_le_bytes());
        let print = record_print(&bytes);
        whole = (whole ^ print).wrapping_mul(K);
        whole ^= whole >> 29;
        let constant = tag == VIEW_TAG && generation >> super::KIND_SHIFT == super::CONSTANT;
        let part = if constant {
            // The size's code: the 15 bits above the address's 47.
            let code = (generation & super::GENERATIONS) >> (super::CONSTANT_ADDRESS_BITS - 32);
            u64::from(code) | (1 << 40)
        } else {
            print
        };
        shape = (shape ^ part).wrapping_mul(K);
        shape ^= shape >> 29;
    }
    (whole, shape)
}

/// Whether a buffer view off its buffer's elements gets a copy of its own
/// bytes (`VICTORY_VIEW_OWN_COPY=0`: it is refused and reads zeros, as
/// before).
fn own_copy_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_VIEW_OWN_COPY").is_none_or(|v| v != "0"))
}

/// The title memory (start, bytes) of a buffer view that cannot be made on
/// the host copy of its buffer: `count` elements of `element` bytes from
/// element `first` of the buffer at `base`, which lies `offset` bytes into
/// that copy, where `offset` is not a whole number of elements and the view
/// cannot be a raw view of the same bytes either ([`raw_window`]:
/// `unknown`, the view has no format, and `stride` is its structure's).
/// The host counts a view's first element from its buffer's start, so such
/// a view has no host view there; it is made on a copy of its own bytes
/// (`crate::shadow::exact`), where it starts at element 0. `None`: the
/// view is made on its buffer's copy, as every other.
fn own_bytes(offset: u64, base: u64, first: u64, count: u32, element: u64, stride: u32, unknown: bool) -> Option<(u64, u64)> {
    own_bytes_if(own_copy_on(), offset, base, first, count, element, stride, unknown)
}

#[allow(clippy::too_many_arguments)]
fn own_bytes_if(
    on: bool,
    offset: u64,
    base: u64,
    first: u64,
    count: u32,
    element: u64,
    stride: u32,
    unknown: bool,
) -> Option<(u64, u64)> {
    if !on || element == 0 || count == 0 || offset.is_multiple_of(element) {
        return None;
    }
    if unknown && raw_window(offset, first, count, stride).is_some() {
        return None;
    }
    let start = base.checked_add(first.checked_mul(element)?)?;
    Some((start, u64::from(count) * element))
}

/// Of a buffer view: its first element, its elements, the bytes of one (a
/// raw view's: 4), its structure's stride, and whether it has no format.
/// As [`buffer_srv`] and [`buffer_uav`] read them from the same words.
fn buffer_fields(view: &View) -> Option<(u64, u32, u64, u32, bool)> {
    const BUFFER: u32 = 1;
    let (words, unordered): (&[u32; 10], bool) = match view {
        View::Shader(_, Some(d)) if d[1] == BUFFER => (d, false),
        View::Unordered(_, _, Some(d)) if d[1] == BUFFER => (d, true),
        View::Placed(unordered, resource, d) if resource[0] == BUFFER => (d[..10].try_into().ok()?, *unordered),
        _ => return None,
    };
    if unordered {
        let d = uav_desc(words);
        // SAFETY: a buffer view's union member.
        let b = unsafe { d.Anonymous.Buffer };
        let element = if b.StructureByteStride > 0 {
            u64::from(b.StructureByteStride)
        } else if b.Flags.0 & D3D12_BUFFER_UAV_FLAG_RAW.0 != 0 {
            4
        } else {
            crate::resource::element(d.Format.0 as u32).map_or(0, |(bytes, _)| bytes)
        };
        Some((b.FirstElement, b.NumElements, element, b.StructureByteStride, d.Format == DXGI_FORMAT_UNKNOWN))
    } else {
        let d = srv_desc(words);
        // SAFETY: a buffer view's union member.
        let b = unsafe { d.Anonymous.Buffer };
        Some((b.FirstElement, b.NumElements, element_size(&d), b.StructureByteStride, d.Format == DXGI_FORMAT_UNKNOWN))
    }
}

/// A structured buffer view (`first`, `count` elements of `stride` bytes,
/// `offset` bytes into its host copy) as a raw view of the same bytes:
/// its first dword and its dwords. Translated shaders read untyped buffers
/// as raw bytes at `element * stride + offset` (the stride from the
/// used-resource entry, or from the table by heap slot for a buffer picked
/// by index), and a raw read through a structured view gives zeros on
/// NVIDIA (reported upstream with PR #193; structured reads through raw
/// views were right there). So the host's view is raw whenever it can be:
/// the bytes must start on 16 (the host's raw view alignment) and be whole
/// dwords. A view that cannot stays structured.
fn raw_window(offset: u64, first: u64, count: u32, stride: u32) -> Option<(u64, u32)> {
    if stride == 0 {
        return None;
    }
    let start = first.checked_mul(u64::from(stride))?.checked_add(offset)?;
    let bytes = u64::from(count) * u64::from(stride);
    (start % 16 == 0 && bytes % 4 == 0)
        .then(|| u32::try_from(bytes / 4).ok().map(|dwords| (start / 4, dwords)))
        .flatten()
}

/// Whether the host accepts a buffer view with these fields of a buffer of
/// `width` bytes. It removes the device for one it does not (view creation
/// returns nothing), and the console is laxer: the title's heap holds
/// views past their memory's end, of no elements, of typeless formats
/// without the raw flag, with strides the host has no structured buffers
/// for. Since every buffer view of the heap is made for shaders that pick
/// them by index, one such view ended the run (2026-11-24, run 10).
fn buffer_view_ok(format: DXGI_FORMAT, first: u64, count: u32, stride: u32, raw: bool, width: u64) -> bool {
    use crate::resource::family;
    let f = format.0 as u32;
    let element = if raw {
        // raw: R32 typeless, counted in dwords, starting on 16 bytes
        if format != DXGI_FORMAT_R32_TYPELESS || stride != 0 || !first.is_multiple_of(4) {
            return false;
        }
        4
    } else if stride > 0 {
        // structured: no format, a stride the host takes
        if format != DXGI_FORMAT_UNKNOWN || stride > 2048 || !stride.is_multiple_of(4) {
            return false;
        }
        u64::from(stride)
    } else {
        // typed: a format with a size that is not typeless
        let typeless = family(f) == f && family(f + 1) == f;
        match crate::resource::element(f) {
            Some((bytes, 1)) if f != 0 && !typeless && bytes > 0 => bytes,
            _ => return false,
        }
    };
    count > 0
        && first
            .checked_add(u64::from(count))
            .and_then(|end| end.checked_mul(element))
            .is_some_and(|end| end <= width)
}

fn buffer_srv(
    address: u64,
    len: u64,
    mut desc: D3D12_SHADER_RESOURCE_VIEW_DESC,
    at: D3D12_CPU_DESCRIPTOR_HANDLE,
) -> Option<Kept> {
    let shadow = crate::shadow::find(address, len)?;
    let offset = shadow.offset(address);
    // Off the elements of that copy: on a copy of its own bytes, from its
    // element 0 (`own_bytes`).
    let (shadow, offset) = {
        // SAFETY: a buffer view's union member.
        let b = unsafe { desc.Anonymous.Buffer };
        let unknown = desc.Format == DXGI_FORMAT_UNKNOWN;
        match own_bytes(offset, address, b.FirstElement, b.NumElements, element_size(&desc), b.StructureByteStride, unknown)
            .and_then(|(start, bytes)| crate::shadow::exact(start, bytes))
        {
            Some(own) => {
                desc.Anonymous.Buffer.FirstElement = 0;
                (own, 0)
            }
            None => (shadow, offset),
        }
    };
    // A structured view as a raw view of the same bytes (see `raw_window`).
    // SAFETY: a buffer view's union member.
    let structured = unsafe { desc.Anonymous.Buffer };
    let window = (desc.Format == DXGI_FORMAT_UNKNOWN)
        .then(|| raw_window(offset, structured.FirstElement, structured.NumElements, structured.StructureByteStride))
        .flatten();
    if let Some((first, count)) = window {
        desc.Format = DXGI_FORMAT_R32_TYPELESS;
        desc.Anonymous.Buffer = D3D12_BUFFER_SRV {
            FirstElement: first,
            NumElements: count,
            StructureByteStride: 0,
            Flags: D3D12_BUFFER_SRV_FLAG_RAW,
        };
    }
    desc.Format = bit_exact_format(desc.Format);
    let element = element_size(&desc);
    // SAFETY: a buffer view's union member.
    let buffer = unsafe { &mut desc.Anonymous.Buffer };
    if window.is_none() {
        if element == 0 || offset % element != 0 {
            once!(
                offset,
                element,
                "buffer view not on an element of its host copy"
            );
            return None;
        }
        buffer.FirstElement += offset / element;
    }
    let (first, count, stride) = (buffer.FirstElement, buffer.NumElements, buffer.StructureByteStride);
    let raw = buffer.Flags.0 & D3D12_BUFFER_SRV_FLAG_RAW.0 != 0;
    // SAFETY: a live buffer.
    let width = unsafe { shadow.buffer.GetDesc() }.Width;
    if !buffer_view_ok(desc.Format, first, count, stride, raw, width) {
        REFUSED_VIEWS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        once!(
            format = desc.Format.0,
            first,
            count,
            stride,
            raw,
            width,
            "buffer view the host would refuse left null"
        );
        return None;
    }
    // The console has no component mapping; one the host does not know is the default's.
    if desc.Shader4ComponentMapping != D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING {
        desc.Shader4ComponentMapping = D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING;
    }
    let host = host()?;
    // SAFETY: a live buffer and a slot of our heap.
    unsafe {
        host.device
            .CreateShaderResourceView(&shadow.buffer, Some(&desc), at)
    };
    Some(Some(shadow.buffer.clone()))
}

/// An unordered access view of title buffer memory at `address` (`len`
/// bytes) on its host copy, as [`buffer_srv`]; false if the copy cannot be
/// written by shaders (upload memory).
/// shortcut: what shaders write stays in the host copy; title memory (and
/// so the CPU, and copies run on the CPU) does not see it.
fn buffer_uav(
    address: u64,
    len: u64,
    mut desc: D3D12_UNORDERED_ACCESS_VIEW_DESC,
    at: D3D12_CPU_DESCRIPTOR_HANDLE,
) -> Option<Kept> {
    let shadow = crate::shadow::find(address, len)?;
    // Off the elements of that copy: on a copy of its own bytes, from its
    // element 0 (`own_bytes`).
    let (shadow, own) = {
        // SAFETY: a buffer view's union member.
        let b = unsafe { desc.Anonymous.Buffer };
        let element = if b.StructureByteStride > 0 {
            u64::from(b.StructureByteStride)
        } else if b.Flags.0 & D3D12_BUFFER_UAV_FLAG_RAW.0 != 0 {
            4
        } else {
            crate::resource::element(desc.Format.0 as u32).map_or(0, |(bytes, _)| bytes)
        };
        let unknown = desc.Format == DXGI_FORMAT_UNKNOWN;
        match own_bytes(shadow.offset(address), address, b.FirstElement, b.NumElements, element, b.StructureByteStride, unknown)
            .and_then(|(start, bytes)| crate::shadow::exact(start, bytes))
        {
            Some(own) => {
                desc.Anonymous.Buffer.FirstElement = 0;
                (own, true)
            }
            None => (shadow, false),
        }
    };
    // SAFETY: a live buffer.
    let flags = unsafe { shadow.buffer.GetDesc() }.Flags;
    if flags.0 & D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS.0 == 0 {
        once!("unordered access to a buffer whose host copy shaders cannot write");
        return None;
    }
    // SAFETY: a buffer view's union member.
    let buffer = unsafe { &mut desc.Anonymous.Buffer };
    let element = if buffer.StructureByteStride > 0 {
        u64::from(buffer.StructureByteStride)
    } else if buffer.Flags.0 & D3D12_BUFFER_UAV_FLAG_RAW.0 != 0 {
        4
    } else {
        crate::resource::element(desc.Format.0 as u32).map_or(0, |(bytes, _)| bytes)
    };
    let offset = if own { 0 } else { shadow.offset(address) };
    // A structured view as a raw view of the same bytes (see `raw_window`).
    let window = (desc.Format == DXGI_FORMAT_UNKNOWN)
        .then(|| raw_window(offset, buffer.FirstElement, buffer.NumElements, buffer.StructureByteStride))
        .flatten();
    if let Some((first, count)) = window {
        buffer.FirstElement = first;
        buffer.NumElements = count;
        buffer.StructureByteStride = 0;
        buffer.Flags = D3D12_BUFFER_UAV_FLAG_RAW;
    } else {
        if element == 0 || offset % element != 0 {
            once!(offset, element, "unordered buffer view not on an element of its host copy");
            return None;
        }
        buffer.FirstElement += offset / element;
    }
    buffer.CounterOffsetInBytes = 0;
    let (first, count, stride) = (buffer.FirstElement, buffer.NumElements, buffer.StructureByteStride);
    let raw = buffer.Flags.0 & D3D12_BUFFER_UAV_FLAG_RAW.0 != 0;
    desc.Format = bit_exact_format(desc.Format);
    if window.is_some() {
        // (Left out at first: every structured unordered access view was then
        // refused by `buffer_view_ok` and left null, runs 15 and 16.)
        desc.Format = DXGI_FORMAT_R32_TYPELESS;
    }
    // SAFETY: a live buffer.
    let width = unsafe { shadow.buffer.GetDesc() }.Width;
    if !buffer_view_ok(desc.Format, first, count, stride, raw, width) {
        REFUSED_VIEWS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        once!(
            format = desc.Format.0,
            first,
            count,
            stride,
            raw,
            width,
            "unordered buffer view the host would refuse left null"
        );
        return None;
    }
    let host = host()?;
    // SAFETY: a live buffer and a slot of our heap.
    unsafe {
        host.device
            .CreateUnorderedAccessView(&shadow.buffer, None::<&ID3D12Resource>, Some(&desc), at)
    };
    Some(Some(shadow.buffer.clone()))
}

/// Whether the host stores to typed unordered views of `format`.
fn typed_store(format: u32) -> bool {
    static KNOWN: Mutex<Vec<(u32, bool)>> = Mutex::new(Vec::new());
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&(_, ok)) = known.iter().find(|(f, _)| *f == format) {
        return ok;
    }
    let mut support = D3D12_FEATURE_DATA_FORMAT_SUPPORT {
        Format: DXGI_FORMAT(format as i32),
        ..Default::default()
    };
    let ok = host().is_some_and(|h| {
        // SAFETY: a plain query into a struct of its size.
        unsafe {
            h.device.CheckFeatureSupport(
                D3D12_FEATURE_FORMAT_SUPPORT,
                (&raw mut support).cast(),
                size_of_val(&support) as u32,
            )
        }
        .is_ok()
            && support.Support1.0 & D3D12_FORMAT_SUPPORT1_TYPED_UNORDERED_ACCESS_VIEW.0 != 0
    });
    known.push((format, ok));
    ok
}

/// Whether the host can make a shader (or unordered access) view of
/// `texture` in `format` (none: the texture's own). The console allows any
/// view; the host refuses (and removes the device for) views without the
/// resource's permission, of typed depth, and in another format than a
/// typed resource's. A view of a typed texture in another format of its
/// family takes the texture's format.
/// shortcut: such a view (sRGB of UNORM, say) reads without its
/// conversion; cast with castable formats if colors come out wrong.
fn fits(texture: &ID3D12Resource, mut format: Option<&mut DXGI_FORMAT>, unordered: bool) -> bool {
    use crate::resource::{DEPTH_FORMATS, family};
    // SAFETY: a live resource.
    let d = unsafe { texture.GetDesc() };
    let allowed = if unordered {
        d.Flags.0 & D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS.0 != 0
    } else {
        d.Flags.0 & D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE.0 == 0
    };
    let own = d.Format.0 as u32;
    if !allowed || DEPTH_FORMATS.iter().any(|&(typed, _)| typed == own) {
        if unordered {
            crate::resource::DEPTH_UNORDERED[3].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        once!(
            unordered,
            format = own,
            flags = d.Flags.0,
            "view the host does not allow"
        );
        return false;
    }
    // Every family has more than one format, its typeless one first.
    let typeless = family(own) == own && family(own + 1) == own;
    if let Some(format) = format.as_deref_mut()
        && unordered
        && let Some(&(_, linear)) = crate::resource::SRGB
            .iter()
            .find(|&&(s, _)| s == format.0 as u32)
    {
        format.0 = linear as i32;
    }
    let view = format.as_ref().map_or(0, |f| f.0 as u32);
    // A typed unordered view in a format the host cannot store to
    // (B5G5R5A1_UNORM on NVIDIA) removes the device when made, in the
    // texture's own format too: the slot stays null, its writes dropped.
    // The format checked is the one the view is made in. This tree has no
    // castable-format list: a typed texture's view is made in its own
    // format (a stand-in target included), and a typeless texture's view
    // in the format it names.
    let made = if view == 0 || !typeless { own } else { view };
    if unordered && !(view == 0 && typeless) && !typed_store(made) {
        once!(view = made, own, "an unordered view in a format the host cannot store");
        return false;
    }
    if view == 0 {
        return !typeless;
    }
    // A view of a target whose format the host refuses, in the title's
    // format: in the stand-in the host copy has.
    if view != own && crate::resource::target_format(view) == own {
        if let Some(format) = format {
            *format = d.Format;
        }
        return true;
    }
    if family(view) != family(own) {
        once!(view, own, "view format of another family");
        return false;
    }
    if let Some(format) = format
        && !typeless
    {
        *format = d.Format;
    }
    true
}

/// The title's unordered access view of a depth texture, as a view of the
/// texture's colour twin `twin` ([`crate::resource::Twin`]): the same mip
/// and slices, in the colour format of the twin's family for a depth or
/// typeless format (R16_UNORM for 16-bit depth, R32_FLOAT for 32-bit; the
/// bits are the same). Without a description: mip 0 of every slice.
/// The twin of a stencil plane (R8) stands for the views of that plane
/// only, which become R8_UINT views of its one plane; `None` for a view of
/// the depth plane, which the twin does not stand for. The depth plane has
/// a twin of its own, viewed as a depth texture's without stencil: a view
/// in the format of the depth plane of a depth-stencil format (21, 46)
/// takes the twin's colour format too.
fn twin_uav(
    twin: &ID3D12Resource,
    desc: Option<&D3D12_UNORDERED_ACCESS_VIEW_DESC>,
) -> Option<D3D12_UNORDERED_ACCESS_VIEW_DESC> {
    // SAFETY: a live resource.
    let d = unsafe { twin.GetDesc() };
    let mut desc = desc.cloned().unwrap_or_else(|| {
        let mut all = D3D12_UNORDERED_ACCESS_VIEW_DESC {
            ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D,
            ..Default::default()
        };
        if d.DepthOrArraySize > 1 {
            all.ViewDimension = D3D12_UAV_DIMENSION_TEXTURE2DARRAY;
            all.Anonymous.Texture2DArray = D3D12_TEX2D_ARRAY_UAV {
                ArraySize: u32::from(d.DepthOrArraySize),
                ..Default::default()
            };
        }
        all
    });
    // A stencil plane's twin (R8 typeless, 60): the title's view is of the
    // stencil plane if it names plane 1 or a stencil view format (22, 47).
    if d.Format.0 == 60 {
        let mut plane = 0;
        match desc.ViewDimension {
            D3D12_UAV_DIMENSION_TEXTURE2D => {
                // SAFETY: the member the dimension names.
                let mut view = unsafe { desc.Anonymous.Texture2D };
                plane = std::mem::take(&mut view.PlaneSlice);
                desc.Anonymous.Texture2D = view;
            }
            D3D12_UAV_DIMENSION_TEXTURE2DARRAY => {
                // SAFETY: the member the dimension names.
                let mut view = unsafe { desc.Anonymous.Texture2DArray };
                plane = std::mem::take(&mut view.PlaneSlice);
                desc.Anonymous.Texture2DArray = view;
            }
            _ => {}
        }
        if plane != 1 && !matches!(desc.Format.0, 22 | 47) {
            return None;
        }
        desc.Format.0 = 62;
        return Some(desc);
    }
    // None, typeless and depth formats (R16: 0, 53, 55; R32: 0, 39, 40),
    // and those of a depth-stencil format's depth plane (19 to 21, 44 to
    // 46), for the twin of such a plane.
    desc.Format.0 = match (desc.Format.0, d.Format.0) {
        (0 | 53 | 55 | 19..=21 | 44..=46, 53) => 56,
        (0 | 39 | 40 | 19..=21 | 44..=46, 39) => 41,
        (other, _) => other,
    };
    Some(desc)
}

/// The size of a constant buffer view the host takes: 256-byte steps, and
/// at most 4,096 vectors (65,536 bytes, `D3D12_REQ_CONSTANT_BUFFER_ELEMENT_COUNT`).
/// The title names constant views of more (one of 1,306,368 bytes, in the
/// world); `CreateConstantBufferView` with such a size is an invalid call,
/// and NVIDIA removes the device for it (`DXGI_ERROR_INVALID_CALL`), in
/// the frame the view is made. A shader reads at most 4,096 vectors through
/// a constant view, so nothing it can read is lost.
fn constant_view_size(size: u32) -> u32 {
    const MOST: u32 = 4096 * 16;
    // The cap before the rounding (fork pull request #1206): a size within
    // 255 of the largest number would round past it, to 0 in a release
    // build, and a view of no bytes be made with no line said.
    if size > MOST {
        once!(size, "a constant buffer view over 64 KiB, made 64 KiB (the host takes no more)");
        return MOST;
    }
    // A view of no bytes stays one: a shader reads zeros through it, as on the
    // console. Rounded up from 1 it became 256 bytes of whatever lies at its
    // address in the host copy (the ring of per-draw constants among it), other
    // bytes every frame: a floor in the first rooms flickered.
    size.next_multiple_of(256)
}

/// Makes the host descriptor for `view` at `at`: the host resource it
/// views, or `None` if it cannot.
fn make(view: &View, at: D3D12_CPU_DESCRIPTOR_HANDLE) -> Option<Kept> {
    let host = host()?;
    let device = &host.device;
    match view {
        &View::Constant(address, size) => {
            let shadow = crate::shadow::find(address, u64::from(size))?;
            let gpu = shadow.gpu(address);
            if gpu % 256 != 0 {
                once!(
                    address = format_args!("{address:#x}"),
                    "constant buffer not 256-byte aligned on the host"
                );
                return None;
            }
            let desc = D3D12_CONSTANT_BUFFER_VIEW_DESC {
                BufferLocation: gpu,
                SizeInBytes: constant_view_size(size),
            };
            // SAFETY: a slot of our heap; the range lies in the host copy.
            unsafe { device.CreateConstantBufferView(Some(&desc), at) };
            Some(Some(shadow.buffer.clone()))
        }
        View::Shader(resource, desc) => {
            let resource = *resource as crate::object::This;
            if let Some(texture) = crate::resource::host_resource(resource) {
                // The title's views of textures with a stencil plane, as it
                // describes them (format, dimension, component mapping, a
                // pad, then first level, levels, plane): each distinct one
                // once. They say how its shaders read the stencil plane
                // (the lighting takes each pixel's material class and its
                // "inside a room" bit from it).
                #[cfg(feature = "diagnostics")]
                {
                    // SAFETY: a live resource.
                    let own = unsafe { texture.GetDesc() }.Format.0;
                    if matches!(own, 19..=22 | 44..=47) {
                        static SEEN: Mutex<Vec<(i32, Option<[u32; 10]>)>> = Mutex::new(Vec::new());
                        let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
                        if seen.len() < 64 && !seen.contains(&(own, *desc)) {
                            seen.push((own, *desc));
                            tracing::info!(
                                ?resource,
                                texture_format = own,
                                view = ?desc,
                                "shader view of a depth-stencil texture"
                            );
                        }
                    }
                }
                let mut desc = desc.as_ref().map(srv_desc);
                if !fits(texture, desc.as_mut().map(|d| &mut d.Format), false) {
                    return None;
                }
                // Levels on demand (`crate::tiles`): a texture made level by
                // level is shown from the first level that is the title's
                // and has memory, if the title's view starts before it (a
                // level without memory reads zeros: a black texture). The
                // title's own view mostly starts there already.
                if let Some(first) = crate::resource::first_shown(resource)
                    && first > 0
                {
                    // SAFETY: a live resource.
                    let own = unsafe { texture.GetDesc() };
                    // The texture's own view (the title gave none): all of it.
                    let whole = D3D12_SHADER_RESOURCE_VIEW_DESC {
                        Format: own.Format,
                        ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                        Shader4ComponentMapping: 5768,
                        Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                            Texture2D: D3D12_TEX2D_SRV {
                                MostDetailedMip: 0,
                                MipLevels: u32::MAX,
                                PlaneSlice: 0,
                                ResourceMinLODClamp: 0.0,
                            },
                        },
                    };
                    crate::tiles::show_from(desc.get_or_insert(whole), first, u32::from(own.MipLevels));
                }
                // SAFETY: a live texture and a slot of our heap.
                unsafe {
                    device.CreateShaderResourceView(
                        texture,
                        desc.as_ref().map(std::ptr::from_ref),
                        at,
                    )
                };
                Some(Some(texture.clone()))
            } else if let (Some((data, len)), Some(desc)) =
                (crate::resource::buffer_bytes(resource), desc)
            {
                buffer_srv(data as u64, len, srv_desc(desc), at)
            } else {
                None
            }
        }
        View::Unordered(resource, _counter, desc) => {
            let resource = *resource as crate::object::This;
            let Some(texture) = crate::resource::host_resource(resource) else {
                return match (crate::resource::buffer_bytes(resource), desc) {
                    (Some((data, len)), Some(desc)) => {
                        buffer_uav(data as u64, len, uav_desc(desc), at)
                    }
                    _ => None,
                };
            };
            // The first such views of depth textures are logged as the
            // title describes them (format, dimension, then mip, slices and
            // plane): they say which planes shaders write, and as what.
            if crate::resource::depth_and_unordered(resource) {
                static LOGGED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
                if LOGGED.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 512 {
                    tracing::info!(
                        ?resource,
                        view = ?desc,
                        "unordered access view of a depth texture"
                    );
                }
            }
            let mut desc = desc.as_ref().map(uav_desc);
            // A depth texture's unordered access is its colour twin's: the
            // host gives a depth texture none.
            let twin = crate::resource::twin_resource(resource)
                .and_then(|twin| Some((twin, twin_uav(twin, desc.as_ref())?)))
                // A view of the depth plane of a texture with a stencil
                // plane: of that plane's own twin.
                .or_else(|| {
                    let twin = crate::resource::twin_plane_resource(resource)?;
                    Some((twin, twin_uav(twin, desc.as_ref())?))
                });
            let texture = match twin {
                Some((twin, view)) => {
                    desc = Some(view);
                    twin
                }
                None => texture,
            };
            if !fits(texture, desc.as_mut().map(|d| &mut d.Format), true) {
                return None;
            }
            // SAFETY: a live texture and a slot of our heap.
            unsafe {
                device.CreateUnorderedAccessView(
                    texture,
                    None::<&ID3D12Resource>,
                    desc.as_ref().map(std::ptr::from_ref),
                    at,
                )
            };
            Some(Some(texture.clone()))
        }
        View::Sampler(words) => {
            // SAFETY: 13 words in the host's layout.
            let desc = unsafe {
                std::ptr::from_ref(words)
                    .cast::<D3D12_SAMPLER_DESC>()
                    .read_unaligned()
            };
            // SAFETY: a slot of our sampler heap.
            unsafe { device.CreateSampler(&desc, at) };
            Some(None)
        }
        View::ConsoleSampler(words) => {
            let desc = crate::sampler::console(words);
            // SAFETY: a slot of our sampler heap.
            unsafe { device.CreateSampler(&desc, at) };
            Some(None)
        }
        View::Placed(unordered, resource, desc) => {
            if let Some(view) = placed_texture(view) {
                return make(&view, at);
            }
            const BUFFER: u32 = 1;
            if resource[0] != BUFFER {
                // Counted by kind: a shader view lands here only if no
                // resource could be made at its address.
                PLACED_NOT_MADE[usize::from(*unordered)].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                // shortcut: unordered access to a texture the title placed
                // itself is not mirrored; give it a resource as shader
                // views of such textures get when a dispatch writes one.
                once!(dimension = resource[0], "placed unordered texture view not mirrored");
                return None;
            }
            // The resource description's width, after the alignment.
            let len = u64::from(resource[4]) | u64::from(resource[5]) << 32;
            let address = u64::from(desc[10]) | u64::from(desc[11]) << 32;
            let words: &[u32; 10] = desc[..10].try_into().unwrap_or(&[0; 10]);
            // An empty title buffer: nothing to view, and no host copy to
            // look for (#70: such views were in flight at device removals).
            if len == 0 {
                return None;
            }
            if *unordered {
                buffer_uav(address, len, uav_desc(words), at)
            } else {
                buffer_srv(address, len, srv_desc(words), at)
            }
        }
    }
}

/// Placed texture views [`make`] could not make, since the start: shader
/// views (no resource at the address) and unordered access views.
pub(crate) static PLACED_NOT_MADE: [std::sync::atomic::AtomicU64; 2] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 2];

/// Writes of a slot with another view of the placed texture it showed,
/// since the start: the slot kept showing the old view.
pub(crate) static KEPT_VIEWS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Whether a slot written with another view of the placed texture it
/// shows keeps showing the old one until the new is made;
/// `VICTORY_KEEP_VIEWS=0` makes it null at once, as before.
/// Whether the pass over the heap's buffer views goes the short way
/// (`VICTORY_HEAP_FAST=1`; off by default): a slot made already is found
/// without the lock of the made slots ([`HostHeap::made_already`], for draws
/// too), the pass does not put the slots it takes back into its own set, the
/// spans are kept from pass to pass, and the turn over all slots is spread
/// over 16 passes instead of one in 16.
///
/// From myokex/victory-amd (vi-fx3), GPL-3.0-or-later.
pub(crate) fn heap_fast() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("VICTORY_HEAP_FAST").is_ok_and(|v| v == "1"))
}

/// Slots found made without the lock since the last frame line
/// ([`HostHeap::made_already`]).
pub(crate) static MADE_ALREADY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn keep_views() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_KEEP_VIEWS").is_none_or(|v| v != "0"))
}

/// Whether both are shader views of one texture the title placed in
/// memory: the same address and the same resource description, whatever
/// part of it each shows.
fn same_placed_texture(a: &View, b: &View) -> bool {
    match (a, b) {
        (View::Placed(false, resource, desc), View::Placed(false, other, other_desc)) => {
            resource[0] != 1 && resource == other && desc[10..12] == other_desc[10..12]
        }
        _ => false,
    }
}

/// A shader view of a texture the title placed in memory itself, as a view
/// of the resource made for that memory (on first use).
pub(crate) fn placed_texture(view: &View) -> Option<View> {
    const BUFFER: u32 = 1;
    let View::Placed(false, resource, desc) = view else {
        return None;
    };
    if resource[0] == BUFFER {
        return None;
    }
    let address = u64::from(desc[10]) | u64::from(desc[11]) << 32;
    let texture = crate::resource::texture_at(address, resource)?;
    Some(View::Shader(texture as usize, desc[..10].try_into().ok()))
}

/// A null view of the kind `view` is, for a slot whose view the host
/// cannot make: unordered access (to a buffer or a 2D texture) or a shader
/// view. Writes to it are dropped, reads give zeros.
fn null_for(view: &View, at: D3D12_CPU_DESCRIPTOR_HANDLE) {
    let Some(host) = host() else { return };
    let is_buffer = |r: &usize| crate::resource::buffer_bytes(*r as crate::object::This).is_some();
    // Unordered views: whether a buffer, and the title's view dimension.
    let (buffer, dimension) = match view {
        View::Unordered(r, _, desc) => (
            is_buffer(r) || desc.is_some_and(|d| d[1] == 1),
            desc.map(|d| d[1]),
        ),
        View::Placed(true, resource, desc) => (resource[0] == 1, Some(desc[1])),
        // Shader views of buffers read nothing through a null buffer view:
        // a null 2D view where the shader expects a buffer is a mismatch
        // the hardware does not survive in general (GPU-based validation
        // reports it).
        View::Shader(r, desc) if is_buffer(r) || desc.is_some_and(|d| d[1] == 1) => {
            return null_buffer_view(at);
        }
        View::Placed(false, resource, _) if resource[0] == 1 => return null_buffer_view(at),
        // Textures: a null view of the title's dimension (1D, arrays, 3D,
        // cubes), not always 2D.
        View::Shader(_, Some(desc)) => return null_like(desc, at),
        View::Placed(false, _, desc) => {
            return null_like(desc[..10].try_into().unwrap_or(&[0; 10]), at);
        }
        View::Constant(..) => {
            let desc = D3D12_CONSTANT_BUFFER_VIEW_DESC::default();
            // SAFETY: a slot of our heap; a zero location makes a null view.
            return unsafe { host.device.CreateConstantBufferView(Some(&desc), at) };
        }
        _ => return null_view(at),
    };
    let desc = if buffer {
        D3D12_UNORDERED_ACCESS_VIEW_DESC {
            Format: DXGI_FORMAT_R32_UINT,
            ViewDimension: D3D12_UAV_DIMENSION_BUFFER,
            ..Default::default()
        }
    } else {
        null_uav_desc(dimension)
    };
    // SAFETY: a slot of our heap; a null resource is allowed with a desc.
    unsafe {
        host.device.CreateUnorderedAccessView(
            None::<&ID3D12Resource>,
            None::<&ID3D12Resource>,
            Some(&desc),
            at,
        )
    };
}

/// A null texture UAV of the title's view dimension (1D, 1D or 2D arrays,
/// 3D), 2D if it names none: a 2D null view where the shader writes a 3D
/// texture is a mismatch GPU-based validation reports (the world's wind
/// field, CS_CopyWindFieldBeforeUpdateWithSmooth, 2026-11-24).
fn null_uav_desc(dimension: Option<u32>) -> D3D12_UNORDERED_ACCESS_VIEW_DESC {
    let mut desc = D3D12_UNORDERED_ACCESS_VIEW_DESC {
        Format: DXGI_FORMAT_R32_UINT,
        ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D,
        ..Default::default()
    };
    match dimension.map(|d| D3D12_UAV_DIMENSION(d as i32)) {
        Some(D3D12_UAV_DIMENSION_TEXTURE1D) => {
            desc.ViewDimension = D3D12_UAV_DIMENSION_TEXTURE1D;
        }
        Some(D3D12_UAV_DIMENSION_TEXTURE1DARRAY) => {
            desc.ViewDimension = D3D12_UAV_DIMENSION_TEXTURE1DARRAY;
            desc.Anonymous.Texture1DArray = D3D12_TEX1D_ARRAY_UAV {
                ArraySize: 1,
                ..Default::default()
            };
        }
        Some(D3D12_UAV_DIMENSION_TEXTURE2DARRAY) => {
            desc.ViewDimension = D3D12_UAV_DIMENSION_TEXTURE2DARRAY;
            desc.Anonymous.Texture2DArray = D3D12_TEX2D_ARRAY_UAV {
                ArraySize: 1,
                ..Default::default()
            };
        }
        Some(D3D12_UAV_DIMENSION_TEXTURE3D) => {
            desc.ViewDimension = D3D12_UAV_DIMENSION_TEXTURE3D;
            desc.Anonymous.Texture3D = D3D12_TEX3D_UAV {
                WSize: u32::MAX,
                ..Default::default()
            };
        }
        _ => {}
    }
    desc
}

/// A buffer view that reads zeros (raw, as translated shaders mostly read
/// buffers).
fn null_buffer_view(at: D3D12_CPU_DESCRIPTOR_HANDLE) {
    let Some(host) = host() else { return };
    let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
        Format: DXGI_FORMAT_R32_TYPELESS,
        ViewDimension: D3D12_SRV_DIMENSION_BUFFER,
        Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
        Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
            Buffer: D3D12_BUFFER_SRV {
                NumElements: 1,
                Flags: D3D12_BUFFER_SRV_FLAG_RAW,
                ..Default::default()
            },
        },
    };
    // SAFETY: a slot of our heap; a null resource is allowed with a desc.
    unsafe {
        host.device
            .CreateShaderResourceView(None::<&ID3D12Resource>, Some(&desc), at)
    };
}

/// A texture view that reads zeros with the dimension (and mip and array
/// counts) of the title's description `words`; 2D if it names none.
fn null_like(words: &[u32; 10], at: D3D12_CPU_DESCRIPTOR_HANDLE) {
    const TEXTURES: std::ops::RangeInclusive<u32> = 2..=10;
    if !TEXTURES.contains(&words[1]) {
        return null_view(at);
    }
    let Some(host) = host() else { return };
    // One mip, one slice or cube, plane 0: fields a null view still checks.
    let mut w = [0u32; 10];
    w[1] = words[1];
    match words[1] {
        6 => {}
        7 => w[5] = 1,
        3 | 5 | 10 => (w[5], w[7]) = (1, 1),
        _ => w[5] = 1,
    }
    let mut desc = srv_desc(&w);
    desc.Format = DXGI_FORMAT_R8G8B8A8_UNORM;
    desc.Shader4ComponentMapping = D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING;
    // SAFETY: a slot of our heap; a null resource is allowed with a desc.
    unsafe {
        host.device
            .CreateShaderResourceView(None::<&ID3D12Resource>, Some(&desc), at)
    };
}

/// A view that reads zeros, for slots whose view the host cannot make.
/// shortcut: slots with no view at all (kind unknown) get this null 2D
/// view; null buffer views there did not stop the world's low-address
/// page faults (2026-11-24, run w10), so they are not the cause.
/// (Neptune) Whether the view is a shader's view of a texture.
fn shows_texture(view: &View) -> bool {
    const BUFFER: u32 = 1;
    match view {
        View::Placed(false, resource, _) => resource[0] != BUFFER,
        View::Shader(r, _) => crate::resource::buffer_bytes(*r as crate::object::This).is_none(),
        _ => false,
    }
}

fn null_view(at: D3D12_CPU_DESCRIPTOR_HANDLE) {
    let Some(host) = host() else { return };
    let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
        Format: DXGI_FORMAT_R8G8B8A8_UNORM,
        ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
        Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
        Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
            Texture2D: D3D12_TEX2D_SRV {
                MipLevels: 1,
                ..Default::default()
            },
        },
    };
    // SAFETY: a slot of our heap; a null resource is allowed with a desc.
    unsafe {
        host.device
            .CreateShaderResourceView(None::<&ID3D12Resource>, Some(&desc), at)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A constant view is made in 256-byte steps and at most 64 KiB, the
    /// most the host takes (a larger size removes the device on NVIDIA).
    #[test]
    fn constant_views_are_at_most_64_kib() {
        assert_eq!(constant_view_size(0), 0);
        assert_eq!(constant_view_size(1), 256);
        assert_eq!(constant_view_size(16), 256);
        assert_eq!(constant_view_size(256), 256);
        assert_eq!(constant_view_size(65_536), 65_536);
        assert_eq!(constant_view_size(1_306_368), 65_536);
        assert_eq!(constant_view_size(65_537), 65_536);
        assert_eq!(constant_view_size(u32::MAX), 65_536);
        assert_eq!(constant_view_size(u32::MAX - 100), 65_536);
    }

    /// Typed buffer views of 32-bit integer formats are made in the float
    /// format of the same width (the shaders' float loads and stores then
    /// move the bits); every other format is the title's.
    #[test]
    fn typed_buffer_views_of_32_bit_integers_move_bits() {
        for (title, host) in [
            (DXGI_FORMAT_R32_UINT, DXGI_FORMAT_R32_FLOAT),
            (DXGI_FORMAT_R32_SINT, DXGI_FORMAT_R32_FLOAT),
            (DXGI_FORMAT_R32G32_UINT, DXGI_FORMAT_R32G32_FLOAT),
            (DXGI_FORMAT_R32G32B32_SINT, DXGI_FORMAT_R32G32B32_FLOAT),
            (DXGI_FORMAT_R32G32B32A32_UINT, DXGI_FORMAT_R32G32B32A32_FLOAT),
        ] {
            assert_eq!(bit_exact_format(title), host);
            assert_eq!(
                crate::resource::element(title.0 as u32),
                crate::resource::element(host.0 as u32)
            );
        }
        for kept in [
            DXGI_FORMAT_R32_FLOAT,
            DXGI_FORMAT_R32_TYPELESS,
            DXGI_FORMAT_UNKNOWN,
            DXGI_FORMAT_R16G16_UINT,
            DXGI_FORMAT_R8G8B8A8_UNORM,
        ] {
            assert_eq!(bit_exact_format(kept), kept);
        }
    }

    /// The unsigned twin of a 16-bit float or signed format has its layout,
    /// and only buffer views in such a format are shown as another view.
    #[test]
    fn only_16_bit_float_and_signed_buffer_views_get_an_unsigned_twin() {
        for (format, unsigned) in [(10, 12), (14, 12), (34, 36), (38, 36), (54, 57), (59, 57)] {
            assert_eq!(half_format(format), Some(unsigned));
            assert_eq!(
                crate::resource::element(format),
                crate::resource::element(unsigned),
                "format {format}"
            );
        }
        // The unsigned formats themselves, normalised 16-bit formats, and
        // wider and narrower ones.
        for other in [0, 12, 36, 57, 11, 13, 35, 37, 56, 58, 42, 17, 30, 61] {
            assert_eq!(half_format(other), None, "format {other}");
        }
        const BUFFER: u32 = 1;
        let words = |format: u32, dimension: u32| [format, dimension, 5768, 0, 0, 0, 64, 0, 0, 0];
        // R16G16B16A16_FLOAT: a buffer of halves a program moves as they are.
        assert_eq!(
            half_view(&View::Unordered(7, 0, Some(words(10, BUFFER)))),
            Some(View::Unordered(7, 0, Some(words(12, BUFFER))))
        );
        assert_eq!(
            half_view(&View::Shader(7, Some(words(54, BUFFER)))),
            Some(View::Shader(7, Some(words(57, BUFFER))))
        );
        let mut placed = [0u32; 16];
        placed[..10].copy_from_slice(&words(38, BUFFER));
        placed[10] = 0x1234_0000;
        let mut twin = placed;
        twin[0] = 36;
        let memory = [BUFFER, 0, 0, 0, 512, 0, 1, 0x1_0001, 0, 1, 0, 1, 0, 0];
        assert_eq!(
            half_view(&View::Placed(true, memory, placed)),
            Some(View::Placed(true, memory, twin))
        );
        // The title's kind (R16G16B16A16_UINT and R16_UINT buffers), a
        // texture view (dimension 4: 2D), a view without a description, a
        // constant buffer: the title's own.
        assert_eq!(
            half_view(&View::Unordered(7, 0, Some(words(12, BUFFER)))),
            None
        );
        assert_eq!(half_view(&View::Shader(7, Some(words(57, BUFFER)))), None);
        assert_eq!(half_view(&View::Unordered(7, 0, Some(words(10, 4)))), None);
        assert_eq!(half_view(&View::Shader(7, None)), None);
        assert_eq!(half_view(&View::Constant(0x1000, 256)), None);
    }

    /// The buffer views through which the integers a shader moves halves
    /// as are not what the console gives are named; the title's are not.
    #[test]
    fn views_whose_values_the_console_would_convert_are_named() {
        const BUFFER: u32 = 1;
        let words = |format: u32, dimension: u32| [format, dimension, 5768, 0, 0, 0, 64, 0, 0, 0];
        for exact in [10, 12, 14, 34, 36, 38, 54, 57, 59, 25, 30, 50, 62] {
            let view = View::Unordered(7, 0, Some(words(exact, BUFFER)));
            assert_eq!(half_inexact(&view), None, "format {exact}");
        }
        // R32_FLOAT, R32_UINT, R16G16B16A16_UNORM, R8G8B8A8_UNORM, R8_SINT,
        // and a structured or raw view (no format).
        for inexact in [41, 42, 11, 28, 64, 0] {
            let view = View::Shader(7, Some(words(inexact, BUFFER)));
            assert_eq!(half_inexact(&view), Some(inexact));
        }
        let mut placed = [0u32; 16];
        placed[..10].copy_from_slice(&words(41, BUFFER));
        let memory = [BUFFER, 0, 0, 0, 512, 0, 1, 0x1_0001, 0, 1, 0, 1, 0, 0];
        assert_eq!(half_inexact(&View::Placed(true, memory, placed)), Some(41));
        // Not a buffer view.
        assert_eq!(half_inexact(&View::Shader(7, Some(words(41, 4)))), None);
        assert_eq!(half_inexact(&View::Constant(0x1000, 256)), None);
    }

    /// The two ways a translated `buffer_load_format_d16_xyzw` and
    /// `buffer_store_format_d16_xyzw` have moved a typed buffer's 16-bit
    /// channels, on the host device, over a buffer that holds every 16-bit
    /// pattern. As unsigned integers through an unsigned view (the title's
    /// own R16G16B16A16_UINT, or the twin `half_view` gives a float one)
    /// every pattern comes back as it was. By way of floats, as before
    /// (load as floats, each to its half's bits; each half widened and
    /// stored as a float): through the title's integer view that is
    /// outside what D3D12 defines, and what the device gives is printed,
    /// not checked (1 pattern of 65,536 on the cards tried: the network
    /// that moves the title's faces computed zeros).
    #[test]
    fn halves_cross_an_unsigned_buffer_view_unchanged() {
        const MOVES: &str = r#"
#define RS "DescriptorTable(UAV(u0, numDescriptors=2))"
#ifdef BY_FLOATS
RWBuffer<float4> from : register(u0);
RWBuffer<float4> to : register(u1);
#else
RWBuffer<uint4> from : register(u0);
RWBuffer<uint4> to : register(u1);
#endif
[RootSignature(RS)]
[numthreads(64, 1, 1)]
void BY_FLOATS_OR_NOT(uint3 id : SV_DispatchThreadID) {
#ifdef BY_FLOATS
    uint4 h = f32tof16(from[id.x]);
#else
    uint4 h = from[id.x] & 0xffff;
#endif
    uint low = h.x | h.y << 16;
    uint high = h.z | h.w << 16;
#ifdef BY_FLOATS
    to[id.x] = float4(f16tof32(low), f16tof32(low >> 16), f16tof32(high), f16tof32(high >> 16));
#else
    to[id.x] = uint4(low & 0xffff, low >> 16, high & 0xffff, high >> 16);
#endif
}
"#;
        const ELEMENTS: usize = 1 << 14;
        const BYTES: u64 = ELEMENTS as u64 * 8;
        const TITLES: u32 = 12; // R16G16B16A16_UINT
        let Some(host) = host() else {
            return; // no host GPU
        };
        let heap: ID3D12DescriptorHeap = {
            let desc = D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                NumDescriptors: 2,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                NodeMask: 0,
            };
            // SAFETY: plain heap creation.
            unsafe { host.device.CreateDescriptorHeap(&desc) }.expect("a view heap")
        };
        // How many of the 65,536 patterns come back as they were, moved by
        // the program `by_floats` or not, through views in `format`.
        let moved = |by_floats: bool, format: u32| -> usize {
            let source = if by_floats {
                MOVES
                    .replace("BY_FLOATS_OR_NOT", "main")
                    .replace("#ifdef BY_FLOATS", "#if 1")
            } else {
                MOVES
                    .replace("BY_FLOATS_OR_NOT", "main")
                    .replace("#ifdef BY_FLOATS", "#if 0")
            };
            let code = crate::host::compile(
                &source,
                windows::core::s!("main"),
                windows::core::s!("cs_5_1"),
            )
            .expect("the test's shader");
            let (from, filled) = host.shared_buffer(BYTES).expect("a buffer");
            let (to, result) = host.shared_buffer(BYTES).expect("a buffer");
            // SAFETY: the shader's own root signature and plain creation
            // calls; both mappings hold `BYTES` bytes; the views are of
            // live buffers, in slots of the heap made above; an open list.
            unsafe {
                let root: ID3D12RootSignature = host
                    .device
                    .CreateRootSignature(0, &code)
                    .expect("a root signature");
                let pso: ID3D12PipelineState = host
                    .device
                    .CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                        pRootSignature: std::mem::transmute_copy(&root),
                        CS: D3D12_SHADER_BYTECODE {
                            pShaderBytecode: code.as_ptr().cast(),
                            BytecodeLength: code.len(),
                        },
                        ..Default::default()
                    })
                    .expect("a pipeline");
                let filled = std::slice::from_raw_parts_mut(filled.cast::<u16>(), ELEMENTS * 4);
                for (pattern, half) in filled.iter_mut().enumerate() {
                    *half = pattern as u16;
                }
                std::ptr::write_bytes(result, 0xee, BYTES as usize);
                let view = D3D12_UNORDERED_ACCESS_VIEW_DESC {
                    Format: DXGI_FORMAT(format as i32),
                    ViewDimension: D3D12_UAV_DIMENSION_BUFFER,
                    Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 {
                        Buffer: D3D12_BUFFER_UAV {
                            NumElements: ELEMENTS as u32,
                            ..Default::default()
                        },
                    },
                };
                let start = heap.GetCPUDescriptorHandleForHeapStart();
                let step = host
                    .device
                    .GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV)
                    as usize;
                host.device.CreateUnorderedAccessView(
                    &from,
                    None::<&ID3D12Resource>,
                    Some(&view),
                    start,
                );
                let second = D3D12_CPU_DESCRIPTOR_HANDLE {
                    ptr: start.ptr + step,
                };
                host.device.CreateUnorderedAccessView(
                    &to,
                    None::<&ID3D12Resource>,
                    Some(&view),
                    second,
                );
                let list = host.new_list().expect("a host list");
                list.list.SetDescriptorHeaps(&[Some(heap.clone())]);
                list.list.SetComputeRootSignature(&root);
                list.list.SetPipelineState(&pso);
                list.list
                    .SetComputeRootDescriptorTable(0, heap.GetGPUDescriptorHandleForHeapStart());
                list.list.Dispatch(ELEMENTS as u32 / 64, 1, 1);
                list.close();
                host.execute(&[&list]);
                assert!(
                    host.device.GetDeviceRemovedReason().is_ok(),
                    "the device, after views in format {format}"
                );
                let result = std::slice::from_raw_parts(result.cast::<u16>(), ELEMENTS * 4);
                (0..=u16::MAX)
                    .filter(|&p| result[usize::from(p)] == p)
                    .count()
            }
        };
        // A float view of halves is shown as the title's kind of view.
        assert_eq!(half_format(10), Some(TITLES));
        let unsigned = moved(false, TITLES);
        let by_floats = moved(true, TITLES);
        eprintln!(
            "halves through an R16G16B16A16_UINT buffer view: {unsigned} of 65536 patterns came back unchanged moved as unsigned integers, {by_floats} moved by way of floats"
        );
        assert_eq!(
            unsigned, 65_536,
            "patterns unchanged, moved as unsigned integers"
        );
    }

    /// A null texture UAV keeps the title's dimension (3D for the world's
    /// wind field), and is 2D when the title names none.
    #[test]
    fn null_uavs_keep_the_titles_dimension() {
        let d = null_uav_desc(Some(8));
        assert_eq!(d.ViewDimension, D3D12_UAV_DIMENSION_TEXTURE3D);
        // SAFETY: the member the dimension names.
        assert_eq!(unsafe { d.Anonymous.Texture3D.WSize }, u32::MAX);
        let d = null_uav_desc(Some(5));
        assert_eq!(d.ViewDimension, D3D12_UAV_DIMENSION_TEXTURE2DARRAY);
        // SAFETY: the member the dimension names.
        assert_eq!(unsafe { d.Anonymous.Texture2DArray.ArraySize }, 1);
        let dimension = |d| null_uav_desc(d).ViewDimension;
        assert_eq!(dimension(Some(2)), D3D12_UAV_DIMENSION_TEXTURE1D);
        assert_eq!(dimension(Some(4)), D3D12_UAV_DIMENSION_TEXTURE2D);
        assert_eq!(dimension(None), D3D12_UAV_DIMENSION_TEXTURE2D);
        // Multisampled UAVs need a cap; they stay 2D.
        assert_eq!(dimension(Some(6)), D3D12_UAV_DIMENSION_TEXTURE2D);
    }

    /// What the texture code asks of the spans (levels on demand): where
    /// the next texture starts inside a span, the lowest level a view of a
    /// texture shows, and a texture's slots.
    #[test]
    fn spans_say_the_next_start_and_the_lowest_level_viewed() {
        let mut spans = Spans::default();
        // A 512x512 texture of 0x56000 bytes viewed from levels 3 and 1,
        // and the next one 0x6000 after it (run 188).
        spans.note(1, 0x1_0000, 0x1_0000 + 0x5_6000, true);
        spans.shows(1, 3);
        spans.note(2, 0x1_0000, 0x1_0000 + 0x5_6000, true);
        spans.shows(2, 1);
        spans.note(3, 0x1_6000, 0x1_6000 + 0x5_6000, true);
        assert_eq!(spans.next_start(0x1_0000, 0x1_0000 + 0x5_6000), Some(0x1_6000));
        assert_eq!(spans.next_start(0x1_6000, 0x1_6000 + 0x5_6000), None);
        assert_eq!(spans.first_viewed(0x1_0000), Some(1));
        assert_eq!(spans.first_viewed(0x1_6000), None);
        assert_eq!(spans.slots_at(0x1_0000), vec![1, 2]);
        // The view from level 1 goes: the texture is viewed from level 3.
        spans.forget(2);
        assert_eq!(spans.first_viewed(0x1_0000), Some(3));
    }

    /// Views of one placed texture are told from views of others by the
    /// address and the resource description, not by what they show.
    #[test]
    fn views_of_one_placed_texture_are_told_by_address_and_description() {
        let texture = [3, 0, 0, 0, 512, 0, 512, 0x8_0001, 98, 1, 0, 0x105, 0, 0];
        let view = |resource: [u32; 14], first_mip: u32, address: u32| {
            let mut desc = [0u32; 16];
            (desc[0], desc[1], desc[4], desc[5], desc[10], desc[11]) = (98, 4, first_mip, 8 - first_mip, address, 0xb);
            View::Placed(false, resource, desc)
        };
        let low = view(texture, 3, 0x1000_0000);
        // more mips of the same texture
        assert!(same_placed_texture(&low, &view(texture, 0, 0x1000_0000)));
        // another address, another description, a buffer, an unordered view
        assert!(!same_placed_texture(&low, &view(texture, 3, 0x2000_0000)));
        let mut wider = texture;
        wider[4] = 1024;
        assert!(!same_placed_texture(&low, &view(wider, 3, 0x1000_0000)));
        let mut buffer = texture;
        buffer[0] = 1;
        assert!(!same_placed_texture(&view(buffer, 3, 0x1000_0000), &view(buffer, 3, 0x1000_0000)));
        let View::Placed(_, resource, desc) = low.clone() else { unreachable!() };
        assert!(!same_placed_texture(&low, &View::Placed(true, resource, desc)));
        assert!(!same_placed_texture(&low, &View::Shader(0, None)));
    }

    /// A null 3D UAV made on the real device leaves it alive.
    #[test]
    fn null_3d_uav_is_accepted_by_the_device() {
        let Some(host) = host() else {
            return; // no host GPU
        };
        let Some(heap) = HostHeap::new(false, 4) else {
            return;
        };
        let view = View::Unordered(0, 0, Some([28, 8, 0, 0, 0, 0, 0, 0, 0, 0]));
        null_for(&view, heap.cpu(0));
        // SAFETY: a plain device query.
        assert!(unsafe { host.device.GetDeviceRemovedReason() }.is_ok());
    }

    /// Dynamic slots stay taken until given back, and runs do not wrap.
    #[test]
    fn a_structured_view_made_raw_passes_the_host_check() {
        // 100 elements of 20 bytes from element 8, in a copy that starts 32
        // bytes before the view's memory: bytes 192..2192.
        let (first, count) = raw_window(32, 8, 100, 20).unwrap();
        assert_eq!((first, count), (48, 500));
        assert!(buffer_view_ok(DXGI_FORMAT_R32_TYPELESS, first, count, 0, true, 4096));
        // the format a raw view must name; the structured one's is refused
        assert!(!buffer_view_ok(DXGI_FORMAT_UNKNOWN, first, count, 0, true, 4096));
        // past the buffer, not on 16 bytes, no elements
        assert!(!buffer_view_ok(DXGI_FORMAT_R32_TYPELESS, first, count, 0, true, 2000));
        assert!(raw_window(4, 0, 100, 20).is_none());
        assert!(!buffer_view_ok(DXGI_FORMAT_R32_TYPELESS, 0, 0, 0, true, 4096));
        // a structured view the host takes as it is
        assert!(buffer_view_ok(DXGI_FORMAT_UNKNOWN, 1, 10, 12, false, 4096));
    }

    /// The queue of textures picked by index serves the slots looked at
    /// before first, then the newest write and the oldest in turns; a
    /// slot whose memory is not there is looked at again after
    /// 1, 2, 4 frames up to the limit; and what the pass reports about a
    /// slot written again meanwhile is dropped.
    #[test]
    fn the_texture_queue_serves_the_newest_writes_first() {
        let mut q = TextureQueue::default();
        // Slots 10..18 written in frames 1..9, slot 5 last.
        for i in 0..8u32 {
            q.written(10 + i, u64::from(i) + 1, 0, false);
        }
        q.written(5, 9, 0, false);
        let order: Vec<u32> = q.due(9, 100).into_iter().map(|d| d.0).collect();
        // newest, oldest, newest, oldest, and so on
        assert_eq!(order, [5, 10, 17, 11, 16, 12, 15, 13, 14]);
        assert_eq!(q.due(9, 2).len(), 2);
        assert_eq!(q.census(9), [9, 9, 0, 0, 8]);
        // Slot 17's memory is not mapped: again next frame, then in 2, 4, 4.
        let write = |q: &TextureQueue, index: u32| q.due(u64::MAX, 100).iter().find(|d| d.0 == index).unwrap().1;
        let w17 = write(&q, 17);
        let mut frame = 9;
        for wait in [1, 2, 4, 4] {
            q.later(17, w17, frame, 4);
            assert!(!q.due(frame + wait - 1, 100).iter().any(|d| d.0 == 17));
            frame += wait;
            // Due again, and ahead of every slot never looked at.
            assert_eq!(q.due(frame, 100)[0].0, 17);
        }
        assert_eq!(q.census(9)[2], 1);
        q.done(17, w17);
        assert!(!q.due(u64::MAX, 100).iter().any(|d| d.0 == 17));
        // Uploaded with part of its memory there: kept, with what was there.
        let w16 = write(&q, 16);
        q.partly(16, w16, 12, 4096);
        assert_eq!(q.mapped(16), 4096);
        assert_eq!(q.due(12, 100)[0].0, 16);
        // The title writes slot 16 again while the pass works on it: what
        // the pass then says about the old write changes nothing.
        q.written(16, 13, 0, false);
        q.done(16, w16);
        q.later(16, w16, 13, 4);
        assert_eq!(q.mapped(16), 0);
        assert_eq!(q.due(13, 100)[0].0, 16);
        // A draw that makes the host slot (`seen`) keeps what the queue knows,
        let w15 = write(&q, 15);
        q.partly(15, w15, 20, 8192);
        q.written(15, 14, 0, true);
        assert_eq!(q.mapped(15), 8192);
        // and queues a slot the queue did not hold.
        q.written(99, 14, 0, true);
        assert!(q.due(14, 100).iter().any(|d| d.0 == 99));
        // A write due later (a table's slot) is not handed out before.
        q.written(98, 14, 16, false);
        assert!(!q.due(15, 100).iter().any(|d| d.0 == 98));
        assert!(q.due(16, 100).iter().any(|d| d.0 == 98));
    }

    /// Slots held back for lack of room on the card are not handed out
    /// until their frame, keep their place, are not counted as waiting
    /// for their memory, and all come back at once when the card has room;
    /// a slot written again meanwhile is the title's new write.
    #[test]
    fn slots_held_for_lack_of_room_come_back_when_there_is_room() {
        let mut q = TextureQueue::default();
        for i in 0..4u32 {
            q.written(20 + i, 1, 0, false);
        }
        let due = q.due(1, 100);
        assert_eq!(due.len(), 4);
        // The card is full: slots 20 and 21 are held back until frame 101.
        for &(index, write) in due.iter().filter(|d| d.0 < 22) {
            q.hold(index, write, 101);
        }
        let now: Vec<u32> = q.due(2, 100).into_iter().map(|d| d.0).collect();
        assert!(!now.contains(&20) && !now.contains(&21));
        assert!(now.contains(&22) && now.contains(&23));
        assert_eq!(q.census(2)[2], 0, "held slots do not wait for their memory");
        // Due again at their frame, in the order they had.
        assert_eq!(q.due(101, 100), due);
        // Slot 21 is written again while held: due as written.
        q.written(21, 3, 0, false);
        assert!(q.due(3, 100).iter().any(|d| d.0 == 21));
        // Room again at frame 5: slot 20 is due at once, and only it was
        // still held as it was.
        assert_eq!(q.room(5), 1);
        assert!(q.due(5, 100).iter().any(|d| d.0 == 20));
        assert_eq!(q.room(6), 0);
    }

    /// The slots a draw names are handed out whatever their turn: not due
    /// yet, or held back for lack of room. One uploaded whole that waits
    /// for another look is not waiting for its upload; put back, it is
    /// due at once as a slot written now, and so is one the queue did not
    /// hold. A slot that waits for its upload already keeps its place.
    #[test]
    fn slots_a_draw_names_are_handed_out_whatever_their_turn() {
        let mut q = TextureQueue::default();
        q.written(5, 1, 0, false);
        q.written(6, 1, 50, false);
        q.written(7, 1, 0, false);
        let due = q.due(1, 100);
        let write = |index: u32| due.iter().find(|d| d.0 == index).map(|d| d.1).unwrap();
        assert!(!due.iter().any(|d| d.0 == 6), "slot 6 is not due before frame 50");
        q.hold(7, write(7), 101);
        let named = |q: &TextureQueue| -> Vec<u32> { q.queued(&[5, 6, 7, 8]).into_iter().map(|d| d.0).collect() };
        assert_eq!(named(&q), [5, 6, 7]);
        assert_eq!(q.queued(&[7]), [(7, write(7))], "with the write the pass hands back");
        q.recheck(5, write(5), 9, (0x1000, 0x100), 1234, 0, 1);
        assert_eq!(named(&q), [6, 7]);
        let six = q.queued(&[6]);
        q.requeue(&[5, 6, 8], 3);
        assert_eq!(named(&q), [5, 6, 7, 8]);
        assert_eq!(q.checked(5), None);
        assert_eq!(q.queued(&[6]), six, "slot 6 waited already: as it was");
        let now: Vec<u32> = q.due(3, 100).into_iter().map(|d| d.0).collect();
        assert!(now.contains(&5) && now.contains(&8) && !now.contains(&6) && !now.contains(&7));
    }

    /// Textures of which only the smallest levels are held, packed into
    /// one another's address range (the three of run 188: 0x2c000 bytes
    /// each at full size, their starts 0x2000 and 0x4000 apart): writing
    /// any of them, in any order and again, leaves the others.
    #[test]
    fn packed_neighbours_stay() {
        let mut spans = Spans::default();
        assert_eq!(spans.rule, Rule::Start);
        let at = 0xb_86bf_8000u64;
        let (a, b, c) = (at, at + 0x2000, at + 0x6000);
        assert!(spans.note(105_998, a, a + 0x2c000, true).is_empty());
        assert!(spans.note(106_004, b, b + 0x2c000, true).is_empty());
        assert!(spans.note(108_521, c, c + 0x2c000, true).is_empty());
        // The first written again (as a title does when levels arrive),
        // from another slot too: its span reaches over the other two.
        assert!(spans.note(7, a, a + 0x2c000, true).is_empty());
        assert!(spans.note(106_004, b, b + 0x2c000, true).is_empty());
        let mut all = spans.slots_in(0, u64::MAX);
        all.sort_unstable();
        assert_eq!(all, [7, 105_998, 106_004, 108_521]);
        // A draw makes a slot of the second texture: it is one of them.
        assert!(spans.note(9, b, b + 0x2c000, false).is_empty());
        assert_eq!(spans.by_slot.get(&9), Some(&b));
    }

    /// A texture written where another starts replaces it: at the same
    /// address with another length, or inside the block of its smallest
    /// levels. The packed neighbours of the one replaced stay.
    #[test]
    fn a_texture_written_at_the_start_of_another_replaces_it() {
        let mut spans = Spans::default();
        let at = 0x7_0000_0000u64;
        assert!(spans.note(1, at, at + 0x2c000, true).is_empty());
        assert!(spans.note(2, at + 0x2000, at + 0x2e000, true).is_empty());
        // Another length from the same start: slot 1 is stale, slot 2 not.
        assert_eq!(spans.note(3, at, at + 0xb000, true), [1]);
        // A start inside the first 4 KiB of slot 3's texture: stale too.
        assert_eq!(spans.note(4, at + 0x800, at + 0x1800, true), [3]);
        // And the other way: a texture that starts just before one.
        assert_eq!(spans.note(5, at + 0x1800, at + 0x4800, true), [2]);
        let mut left = spans.slots_in(0, u64::MAX);
        left.sort_unstable();
        assert_eq!(left, [4, 5]);
        // Exactly 4 KiB apart: both there.
        assert!(spans.note(6, at + 0x2800, at + 0x3800, true).is_empty());
        // A draw's view that clashes is left out, and nothing is stale.
        assert!(spans.note(8, at + 0x900, at + 0x2900, false).is_empty());
        assert_eq!(spans.by_slot.get(&8), None);
        assert_eq!(spans.by_slot.len(), 3);
    }

    /// A slot written with another texture leaves its old span; the same
    /// view written again changes nothing.
    #[test]
    fn a_slot_rewritten_moves_to_its_new_span() {
        let mut spans = Spans::default();
        assert!(spans.note(1, 0x10000, 0x3c000, true).is_empty());
        assert!(spans.note(2, 0x12000, 0x3e000, true).is_empty());
        assert!(spans.note(1, 0x10000, 0x3c000, true).is_empty());
        assert_eq!(spans.slots_in(0x10000, 0x10001), [1]);
        // Slot 1 now views a texture far away.
        assert!(spans.note(1, 0x90000, 0x91000, true).is_empty());
        assert_eq!(spans.slots_in(0x10000, 0x10001), [] as [u32; 0]);
        assert_eq!(spans.slots_in(0x12000, 0x12001), [2]);
        assert_eq!(spans.slots_in(0x90000, 0x90001), [1]);
        spans.forget(1);
        spans.forget(2);
        assert!(spans.by_start.is_empty() && spans.by_slot.is_empty());
    }

    /// Memory the runtime maps, unmaps or writes names the textures that
    /// are there: among packed neighbours the one whose held levels the
    /// range lies in (it ends where the next one starts), and the ones
    /// that start inside the range.
    #[test]
    fn memory_changed_under_packed_neighbours_names_the_ones_there() {
        let mut spans = Spans::default();
        let at = 0x7_0000_0000u64;
        assert!(spans.note(1, at, at + 0x2c000, true).is_empty());
        assert!(spans.note(2, at + 0x2000, at + 0x2e000, true).is_empty());
        assert!(spans.note(3, at + 0x6000, at + 0x32000, true).is_empty());
        // Inside the first one's held levels.
        assert_eq!(spans.slots_in(at + 0x1000, at + 0x2000), [1]);
        // Inside the second's: not the first, which ends where it starts.
        assert_eq!(spans.slots_in(at + 0x3000, at + 0x4000), [2]);
        // Past the last start: the last one.
        assert_eq!(spans.slots_in(at + 0x20000, at + 0x21000), [3]);
        // A range over all of them.
        assert_eq!(spans.slots_in(at, at + 0x8000), [1, 2, 3]);
        // Past the end of all: none.
        assert_eq!(spans.slots_in(at + 0x32000, at + 0x33000), [] as [u32; 0]);
    }

    /// A write names the textures that hold its bytes: the one that
    /// starts where the write starts, not the neighbour before it, whose
    /// held levels end there.
    #[test]
    fn a_write_at_the_start_of_a_packed_texture_names_it_alone() {
        let mut spans = Spans::default();
        let at = 0x7_0000_0000u64;
        assert!(spans.note(1, at, at + 0x2c000, true).is_empty());
        assert!(spans.note(2, at + 0x2000, at + 0x2e000, true).is_empty());
        assert!(spans.note(3, at + 0x6000, at + 0x32000, true).is_empty());
        // A request that fills the second texture's held levels.
        assert_eq!(spans.slots_in(at + 0x2000, at + 0x6000), [1, 2]);
        assert_eq!(spans.slots_holding(at + 0x2000, at + 0x6000), [2]);
        // From inside the first one's held levels on: both.
        assert_eq!(spans.slots_holding(at + 0x1000, at + 0x3000), [1, 2]);
        // A whole 64 KiB page: every texture that starts in it.
        assert_eq!(spans.slots_holding(at, at + 0x10000), [1, 2, 3]);
        // Past the last start, the last one; past all, or no bytes, none.
        assert_eq!(spans.slots_holding(at + 0x20000, at + 0x21000), [3]);
        assert_eq!(spans.slots_holding(at + 0x32000, at + 0x33000), [] as [u32; 0]);
        assert_eq!(spans.slots_holding(at + 0x2000, at + 0x2000), [] as [u32; 0]);
    }

    /// A write behind the guards' back under a placed texture: a slot
    /// waiting for its first upload is left alone, one uploaded before is
    /// counted, and made due two frames on when that is asked for. (The
    /// ranges are handed over here, not through the list all heaps share.)
    #[test]
    fn a_page_write_makes_an_uploaded_texture_slot_due_when_asked() {
        let Some(heap) = HostHeap::new(false, 8) else {
            return; // no host GPU
        };
        let slots = |at: u64| -> Vec<u32> { heap.texture_slots_due(at, 8).0.into_iter().map(|d| d.0).collect() };
        // 64x64 BC7, one mip, at an address no test and no title uses.
        let at = 0x7fed_0000_0000u64;
        let mut desc = [0u32; 16];
        (desc[10], desc[11]) = (at as u32, (at >> 32) as u32);
        let view = View::Placed(false, [3, 0, 0, 0, 64, 0, 64, 0x1_0001, 98, 1, 0, 0x105, 0, 0], desc);
        assert!(heap.note_buffer(1, Some(&view), false).is_empty());
        let written = [(at, at + 0x1000)];
        // Waiting for its first upload: held, not uploaded, nothing done.
        assert_eq!(heap.slots_written_under(&written, 50, true), [1, 0, 0]);
        let (queued, write) = heap.texture_slots_due(u64::MAX, 8).0[0];
        assert_eq!(queued, 1);
        heap.texture_slot_done(1, write, None);
        assert_eq!(slots(u64::MAX), []);
        // Uploaded and out of the queue. Memory elsewhere: nothing.
        assert_eq!(heap.slots_written_under(&[(at + 0x10_0000, at + 0x10_1000)], 60, true), [0, 0, 0]);
        // Under it, counted only: it stays out of the queue.
        assert_eq!(heap.slots_written_under(&written, 60, false), [1, 1, 0]);
        assert_eq!(slots(u64::MAX), []);
        // Under it, asked for: due two frames on, not before.
        assert_eq!(heap.slots_written_under(&written, 60, true), [1, 1, 1]);
        assert_eq!(slots(61), []);
        assert_eq!(slots(62), [1]);
    }

    /// A slot whose texture was uploaded ahead shows it when it is
    /// published, and does not go back into the queue of textures picked by
    /// index for that; one the title wrote again is left alone.
    #[test]
    fn a_published_slot_stays_out_of_the_queue() {
        let Some(heap) = HostHeap::new(false, 8) else {
            return; // no host GPU
        };
        // 64x64 BC7, one mip, at an address no test and no title uses.
        let view = |at: u64| {
            let mut desc = [0u32; 16];
            (desc[0], desc[1], desc[2], desc[5]) = (98, 4, 5768, 1);
            (desc[10], desc[11]) = (at as u32, (at >> 32) as u32);
            View::Placed(false, [3, 0, 0, 0, 64, 0, 64, 0x1_0001, 98, 1, 0, 0x105, 0, 0], desc)
        };
        let title = [0u32; 8];
        let handle = title.as_ptr() as u64;
        crate::descriptor::record(handle, view(0x7fec_0000_0000));
        let (first, key) = crate::descriptor::view_and_key(handle).unwrap();
        assert!(heap.note_buffer(1, Some(&first), false).is_empty());
        let (index, write) = heap.texture_slots_due(u64::MAX, 8).0[0];
        assert_eq!(index, 1);
        // Its upload was recorded: out of the queue, the slot not made yet.
        heap.texture_slot_done(1, write, None);
        assert!(!heap.made(1));
        assert!(heap.publish(1, handle, key));
        assert!(heap.made(1));
        assert!(heap.texture_slots_due(u64::MAX, 8).0.is_empty());
        // Written again since the upload was recorded.
        crate::descriptor::record(handle, view(0x7feb_0000_0000));
        assert!(!heap.publish(1, handle, key));
        assert_ne!(crate::descriptor::view_and_key(handle).unwrap().1, key);
    }

    /// `VICTORY_STALE_TEXTURES=0`: nothing is ever stale, and a view that
    /// overlaps others is left out of the spans, as before.
    #[test]
    fn never_stale_leaves_overlapping_views_out() {
        let mut spans = Spans { rule: Rule::Never, ..Default::default() };
        assert!(spans.note(1, 0x1000, 0x3000, true).is_empty());
        assert!(spans.note(2, 0x2000, 0x4000, true).is_empty());
        assert!(spans.note(3, 0x1000, 0x2000, true).is_empty());
        assert_eq!(spans.slots_in(0, u64::MAX), [1]);
    }

    /// The rule until run 188 (`VICTORY_STALE_TEXTURES=overlap`): a view
    /// written over memory that older views describe otherwise makes
    /// those stale; views of the same span are one texture's.
    #[test]
    fn a_newer_view_of_other_memory_makes_the_older_stale() {
        let mut spans = Spans { rule: Rule::Overlap, ..Default::default() };
        // Three textures side by side, the first in two slots.
        assert!(spans.note(1, 0x1000, 0x3000, true).is_empty());
        assert!(spans.note(2, 0x1000, 0x3000, true).is_empty());
        assert!(spans.note(3, 0x3000, 0x4000, true).is_empty());
        assert!(spans.note(4, 0x8000, 0x9000, true).is_empty());
        // The same slot written with the same span again: nothing changes.
        assert!(spans.note(2, 0x1000, 0x3000, true).is_empty());
        assert_eq!(spans.slots_in(0x2000, 0x3800), [1, 2, 3]);
        assert_eq!(spans.slots_in(0x4000, 0x8000), [] as [u32; 0]);
        // A draw makes a slot whose view overlaps them: left out, nothing stale.
        assert!(spans.note(9, 0x2000, 0x3800, false).is_empty());
        assert_eq!(spans.slots_in(0x2000, 0x3800), [1, 2, 3]);
        // The title writes a texture over the end of the first and all of
        // the second: their three slots are stale.
        let mut stale = spans.note(5, 0x2000, 0x4000, true);
        stale.sort_unstable();
        assert_eq!(stale, [1, 2, 3]);
        assert_eq!(spans.slots_in(0, u64::MAX), [5, 4]);
        // Another start in the same memory: stale in turn. Another length
        // from the same start too.
        assert_eq!(spans.note(6, 0x2800, 0x3000, true), [5]);
        assert_eq!(spans.note(7, 0x2800, 0x2c00, true), [6]);
        // A slot that moves to another texture leaves its span behind.
        assert!(spans.note(7, 0x8000, 0x9000, true).is_empty());
        assert_eq!(spans.slots_in(0x2800, 0x2c00), [] as [u32; 0]);
        assert_eq!(spans.slots_in(0x8000, 0x8001), [4, 7]);
        spans.forget(4);
        spans.forget(7);
        assert!(spans.by_start.is_empty() && spans.by_slot.is_empty());
    }

    /// Memory the runtime maps under a slot's texture makes the slot due
    /// again from the next frame; a stale slot leaves the queue.
    #[test]
    fn remapped_memory_makes_its_texture_slots_due() {
        let Some(heap) = HostHeap::new(false, 8) else {
            return; // no host GPU
        };
        let slots = |at: u64| -> Vec<u32> { heap.texture_slots_due(at, 8).0.into_iter().map(|d| d.0).collect() };
        // 64x64 BC7, one mip, at an address no test and no title uses.
        let at = 0x7fee_0000_0000u64;
        let view = |address: u64, width: u32| {
            let mut desc = [0u32; 16];
            (desc[10], desc[11]) = (address as u32, (address >> 32) as u32);
            View::Placed(false, [3, 0, 0, 0, width, 0, 64, 0x1_0001, 98, 1, 0, 0x105, 0, 0], desc)
        };
        let len = crate::resource::placed_bytes(&[3, 0, 0, 0, 64, 0, 64, 0x1_0001, 98, 1, 0, 0x105, 0, 0]).unwrap();
        assert!(heap.note_buffer(1, Some(&view(at, 64)), false).is_empty());
        let (queued, write) = heap.texture_slots_due(u64::MAX, 8).0[0];
        assert_eq!(queued, 1);
        heap.texture_slot_done(1, write, None);
        assert_eq!(slots(u64::MAX), []);
        // Memory elsewhere: nothing. Under the texture: due from the next frame.
        remapped((at + 2 * len) as usize, 0x1000);
        remapped(at as usize, 0x1000);
        assert_eq!(heap.texture_slots_remapped(50), 1);
        assert_eq!(slots(50), []);
        assert_eq!(slots(51), [1]);
        // A wider texture written at the same address: slot 1 is stale.
        assert_eq!(heap.note_buffer(2, Some(&view(at, 128)), false), [1]);
        assert_eq!(slots(u64::MAX), [2]);
    }

    /// A slot a draw read through a table leaves the queue; the title's
    /// next write of it waits for its draw, and is due after the grace
    /// frames if none reads it.
    #[test]
    fn slots_read_through_tables_leave_the_texture_queue() {
        let Some(heap) = HostHeap::new(false, 8) else {
            return; // no host GPU
        };
        let frame = 100;
        let slots = |at: u64| -> Vec<u32> { heap.texture_slots_due(at, 8).0.into_iter().map(|d| d.0).collect() };
        let texture = View::Placed(false, [3, 0, 0, 0, 4, 0, 4, 0x1_0001, 28, 1, 0, 0x105, 0, 0], [0; 16]);
        assert!(is_texture_view(&texture));
        heap.queue_texture(2, true, false, frame);
        heap.queue_texture(3, true, false, frame);
        assert_eq!(slots(frame), [3, 2]);
        heap.tabled_in(3, true, frame);
        assert_eq!(slots(frame), [2]);
        // Made in place by the draw that read it: still out.
        heap.queue_texture(3, true, true, frame);
        assert_eq!(slots(frame), [2]);
        // Written again in the next frame: due once the grace frames have
        // passed without a draw that reads it.
        heap.queue_texture(3, true, false, frame + 1);
        assert_eq!(slots(frame + TABLED_GRACE), [2]);
        assert_eq!(slots(frame + 1 + TABLED_GRACE), [3, 2]);
        // The draw comes after all: out again.
        heap.tabled_in(3, true, frame + 1);
        assert_eq!(slots(u64::MAX), [2]);
        // A slot of a table no draw read stays queued; its next write waits.
        heap.tabled_in(2, false, frame + 1);
        assert_eq!(slots(frame + 1), [2]);
        heap.queue_texture(2, true, false, frame + 2);
        assert_eq!(slots(frame + 2), []);
        // Long after the last table, a write is due at once.
        heap.queue_texture(2, true, false, frame + 3 + TABLED_FRAMES);
        assert_eq!(slots(frame + 3 + TABLED_FRAMES), [2]);
    }

    #[test]
    fn a_free_run_across_the_place_the_search_starts_from_is_found() {
        let Some(heap) = HostHeap::new(false, 4) else {
            return; // no host GPU
        };
        // Slots 0..8 and 8..16 of the ring: the search now starts at 16.
        assert_eq!((heap.dynamic(8), heap.dynamic(8)), (Some(4), Some(12)));
        // Everything after them, so that only what is given back is free.
        let rest = heap.dynamic - 16;
        assert_eq!(heap.dynamic(rest), Some(4 + 16));
        // The search starts at 0 again. Slots 0..16 back, then 0..12 taken:
        // it starts at 12, with 12..16 free.
        heap.release(heap.id(), 4, 16);
        assert_eq!(heap.dynamic(12), Some(4));
        // 10..12 back: the free run 10..16 lies across 12. Six slots fit
        // only there.
        heap.release(heap.id(), 4 + 10, 2);
        assert_eq!(heap.dynamic(6), Some(4 + 10));
        // And nothing is found where nothing is.
        assert_eq!(heap.dynamic(1), None);
    }

    #[test]
    fn dynamic_bits_finds_runs_and_counts_clears() {
        let mut bits = super::DynamicBits::new(128);
        assert_eq!(bits.find_run(0, 3), Some(0));
        bits.set_taken(0, 3);
        assert_eq!(bits.taken(0), Some(true));
        assert_eq!(bits.taken(3), Some(false));
        assert_eq!(bits.find_run(0, 3), Some(3));
        bits.set_taken(3, 125);
        assert_eq!(bits.find_run(0, 2), None);
        assert_eq!(bits.clear_taken(0, 4), 4);
        assert_eq!(bits.clear_taken(0, 4), 0);
        assert_eq!(bits.find_run(126, 4), Some(0));
        assert_eq!(bits.find_run(120, 6), None);
        let mut ring = super::DynamicBits::new(8);
        ring.set_taken(1, 6);
        assert_eq!(ring.find_run(4, 2), None);
        assert_eq!(ring.clear_taken(1, 6), 6);
        assert_eq!(ring.find_run(4, 2), Some(4));
    }

    #[test]
    fn dynamic_slots_are_given_back_only_to_the_heap_that_took_them() {
        use std::sync::atomic::Ordering::Relaxed;
        let Some(a) = HostHeap::new(false, 4) else {
            return; // no host GPU
        };
        let Some(b) = HostHeap::new(false, 4) else {
            return;
        };
        assert_ne!(a.id(), b.id());
        let first = a.dynamic(2).expect("two dynamic slots");
        let free = a.free.load(Relaxed);
        a.release(b.id(), first, 2);
        assert_eq!(
            a.free.load(Relaxed),
            free,
            "another heap's identity gave the range back"
        );
        a.release(a.id(), first, 2);
        assert_eq!(
            a.free.load(Relaxed),
            free + 2,
            "their own heap did not get the range back"
        );
    }

    #[test]
    fn dynamic_slots_are_held_until_released() {
        let Some(heap) = HostHeap::new(false, 4) else {
            return; // no host GPU
        };
        let a = heap.dynamic(heap.dynamic - 100).unwrap();
        let b = heap.dynamic(60).unwrap();
        assert_eq!((a, b), (4, 4 + heap.dynamic - 100));
        // 40 left at the end: 50 do not fit until something is given back.
        assert_eq!(heap.dynamic(50), None);
        heap.release(heap.id(), a, 50);
        assert_eq!(heap.dynamic(50), Some(4));
        assert_eq!(heap.dynamic(40), Some(4 + heap.dynamic - 40));
    }

    /// Typed buffer views of integer formats are marked in the table of
    /// strides; float, normalized, raw and structured ones are not.
    ///
    /// From codec-d/cool_fox (`f4b48ad`), GPL-3.0-or-later.
    #[test]
    fn integer_typed_buffer_views_are_marked_in_the_table_of_strides() {
        use victory_shader::emit::{VIEW_INTEGER, VIEW_SIGNED};
        // Format, dimension (buffer), first element, count, stride, counter, flags.
        let uav = |format, stride, flags| {
            View::Unordered(0, 0, Some([format, 1, 0, 0, 64, stride, 0, 0, flags, 0]))
        };
        assert_eq!(view_kind(&uav(12, 0, 0)), VIEW_INTEGER, "R16G16B16A16_UINT");
        assert_eq!(view_kind(&uav(59, 0, 0)), VIEW_INTEGER | VIEW_SIGNED, "R16_SINT");
        assert_eq!(view_kind(&uav(10, 0, 0)), 0, "R16G16B16A16_FLOAT");
        assert_eq!(view_kind(&uav(58, 0, 0)), 0, "R16_SNORM");
        assert_eq!(view_kind(&uav(39, 0, 1)), 0, "raw");
        assert_eq!(view_kind(&uav(0, 16, 0)), 0, "structured");
        assert_eq!(view_stride(&uav(12, 0, 0)), Some(8));
    }

    /// Dynamic slots that hold typed integer views publish the packed stride
    /// word, and a later null or raw view clears it.
    ///
    /// From codec-d/cool_fox (`f4b48ad`), GPL-3.0-or-later. `make_listed` is
    /// not on this tree, so only `make_at` / null / raw are checked.
    #[test]
    fn dynamic_slots_populate_and_clear_stride_table() {
        use victory_shader::emit::{VIEW_INTEGER, VIEW_SIGNED};
        let Some(heap) = HostHeap::new(false, 4) else {
            return;
        };
        let Some((_, _, data)) = heap.strides else {
            panic!("view heap should allocate strides table");
        };
        let read_stride = |slot: u32| -> u32 {
            // SAFETY: inside `SLOT_STRIDES_COUNT` mapping of `heap.strides`.
            unsafe { *(data as *const u32).add(slot as usize) }
        };
        let memory = vec![0u64; 1 << 11];
        let addr = (memory.as_ptr() as u64).next_multiple_of(4096);
        let placed_typed = |uav: bool, dxgi_fmt: u32, elems: u32| {
            let resource: [u32; 14] = [1, 0, 0, 0, 4096, 0, 1, 1 | 1 << 16, 0, 1, 0, 1, 0, 0];
            let mut desc = [0u32; 16];
            let words = if uav {
                [dxgi_fmt, 1, 0, 0, elems, 0, 0, 0, 0, 0]
            } else {
                [dxgi_fmt, 1, 5768, 0, 0, 0, elems, 0, 0, 0]
            };
            desc[..10].copy_from_slice(&words);
            (desc[10], desc[11]) = (addr as u32, (addr >> 32) as u32);
            View::Placed(uav, resource, desc)
        };

        let s0 = heap.dynamic(4).unwrap();
        let u16x4 = placed_typed(true, 12, 64);
        heap.make_at(s0, &u16x4);
        assert_eq!(read_stride(s0), 8 | VIEW_INTEGER);

        let s16 = placed_typed(false, 59, 64);
        heap.make_at(s0 + 1, &s16);
        assert_eq!(read_stride(s0 + 1), 2 | VIEW_INTEGER | VIEW_SIGNED);

        let f16x4 = placed_typed(true, 10, 64);
        heap.make_at(s0 + 2, &f16x4);
        assert_eq!(read_stride(s0 + 2), 8);

        heap.make_null(s0);
        assert_eq!(read_stride(s0), 0);
        heap.null_raw_at(s0 + 1);
        assert_eq!(read_stride(s0 + 1), 0);
        heap.null_raw_uav_at(s0 + 2);
        assert_eq!(read_stride(s0 + 2), 0);
    }
}

#[cfg(test)]
mod record_print_tests {
    use super::record_print;

    /// Equal records print alike; a record that differs in any one byte,
    /// or in its length, prints otherwise.
    #[test]
    fn a_record_that_changed_prints_otherwise() {
        let record: Vec<u8> = (0..32u8).map(|i| i.wrapping_mul(37).wrapping_add(5)).collect();
        let print = record_print(&record);
        assert_eq!(print, record_print(&record.clone()));
        for at in 0..32 {
            for bit in 0..8 {
                let mut other = record.clone();
                other[at] ^= 1 << bit;
                assert_ne!(record_print(&other), print, "byte {at} bit {bit}");
            }
        }
        assert_ne!(record_print(&record[..16]), print);
        assert_ne!(record_print(&[0u8; 32]), record_print(&[0u8; 16]));
        // A record of zeros is told from "never looked at" by the caller's `| 1`.
        assert_ne!(record_print(&[0u8; 32]) | 1, 0);
    }
}

#[cfg(test)]
mod own_copy_tests {
    use super::own_bytes_if;

    /// A buffer view gets a copy of its own bytes only when it has no host
    /// view on its buffer's copy: off that copy's elements, and not a
    /// structured view that can be a raw view of the same bytes.
    #[test]
    fn a_view_off_its_copys_elements_gets_its_own_bytes() {
        let base = 0xd_9000_0000u64;
        // On an element: the buffer's copy (the two cases of every run's
        // log are the ones below).
        assert_eq!(own_bytes_if(true, 24, base, 3, 10, 12, 0, false), None);
        assert_eq!(own_bytes_if(true, 0, base, 0, 10, 12, 0, false), None);
        // A typed view of 12-byte elements, 5,222,240 bytes into its copy
        // (8 past an element): its own bytes, from its first element.
        assert_eq!(own_bytes_if(true, 5_222_240, base, 3, 10, 12, 0, false), Some((base + 36, 120)));
        // A structured view of 32-byte elements 8 bytes in: not on 16, so
        // no raw view of the copy either.
        assert_eq!(own_bytes_if(true, 8, base, 2, 4, 32, 32, true), Some((base + 64, 128)));
        // The same 16 bytes in: off its elements, but a raw view of the
        // copy's bytes does (as before).
        assert_eq!(own_bytes_if(true, 16, base, 2, 4, 32, 32, true), None);
        // No elements, no size, or the switch off: as before.
        assert_eq!(own_bytes_if(true, 8, base, 2, 0, 32, 32, true), None);
        assert_eq!(own_bytes_if(true, 8, base, 2, 4, 0, 0, false), None);
        assert_eq!(own_bytes_if(false, 8, base, 2, 4, 32, 32, true), None);
    }
}

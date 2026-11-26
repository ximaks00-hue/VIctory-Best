//! CPU tests for one GetWriteWatch per allocation. Adapted from kelvaroq
//! 0045 `watch/submission_tests.rs`: this tree's journal is process-global
//! and stores 4 KiB parts, so the checks go through `ask_watch_reservations`
//! instead of a local `Journal`.

use super::*;
use windows_sys::Win32::System::Memory::{
    MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc, VirtualFree,
};

struct Reservation(usize);

impl Reservation {
    fn new(bytes: usize) -> Self {
        const MEM_WRITE_WATCH: u32 = 0x20_0000;
        // SAFETY: reserve fresh address space. Each test commits only the pages it needs.
        let at = unsafe {
            VirtualAlloc(std::ptr::null(), bytes, MEM_RESERVE | MEM_WRITE_WATCH, PAGE_READWRITE)
        };
        assert!(!at.is_null());
        Self(at as usize)
    }

    fn commit(&self, offset: usize) -> usize {
        let at = self.0 + offset;
        // SAFETY: the offset is a kernel page inside the live reservation.
        assert_eq!(
            unsafe { VirtualAlloc(at as *const _, KERNEL_PAGE, MEM_COMMIT, PAGE_READWRITE) } as usize,
            at
        );
        at
    }
}

impl Drop for Reservation {
    fn drop(&mut self) {
        ask_once_end();
        // SAFETY: this test owns the entire reservation.
        unsafe { VirtualFree(self.0 as *mut _, 0, MEM_RELEASE) };
    }
}

#[test]
fn calls_and_coverage_for_two_runs_in_one_reservation() {
    let _hold = hold_ask_tests();
    let width = (AHEAD_GAP + 1) * PAGE;
    let memory = Reservation::new(3 * width);
    let left = memory.commit(0);
    let right = memory.commit(2 * width);
    // SAFETY: ordinary stores on the two committed islands.
    unsafe {
        (left as *mut u8).write_volatile(1);
        (right as *mut u8).write_volatile(1);
    }
    let ranges = [(right, right + width), (left, left + width), (left, left + width)];
    let (_asked, calls, pages) = ask_watch_reservations(&ranges);
    assert_eq!(calls, 1, "both runs share one allocation");
    assert_eq!(pages, (3 * width / KERNEL_PAGE) as u64);
    assert!(asked(left, left + width).is_some());
    assert!(asked(right, right + width).is_some());
    let hole = left + width;
    assert!(asked(hole, hole + PAGE).is_none(), "the unrequested gap stays out of the cache");
}

#[test]
fn a_submission_journals_writes_in_holes_and_only_caches_requested_pieces() {
    let _hold = hold_ask_tests();
    let memory = Reservation::new(5 * PAGE);
    let left = memory.commit(0);
    let right = memory.commit(4 * PAGE);
    let gap = memory.commit(2 * PAGE);
    let first = left / PAGE;
    // SAFETY: ordinary title stores to the committed islands.
    unsafe {
        (left as *mut u8).write_volatile(1);
        (gap as *mut u8).write_volatile(1);
    }
    let (before, _, _) = ask_watch_reservations(&[(left, left + PAGE), (right, right + PAGE)]);
    assert!(asked(left, left + PAGE).is_some());
    assert!(asked(gap, gap + PAGE).is_none());
    assert_eq!(kernel_written(first, first + 5).as_deref(), Some(&[][..]));
    let (_, pages) = writes(gap, gap + PAGE, false).expect("watched");
    assert!(
        pages.iter().any(|&(page, at)| page == gap / PAGE && at == before),
        "the reset in the gap was journalled"
    );

    let late = memory.commit(KERNEL_PAGE);
    // SAFETY: both addresses are now committed and writable.
    unsafe {
        (late as *mut u8).write_volatile(2);
        (right as *mut u8).write_volatile(2);
    }
    let (now, _, _) = ask_watch_reservations(&[(left, left + PAGE), (right, right + PAGE)]);
    assert!(now > before);
    for at in [left, right] {
        let (_, seen) = asked(at, at + PAGE).expect("cached");
        assert!(seen.iter().any(|&(page, write)| page == at / PAGE && write == now));
    }
    assert_eq!(kernel_written(first, first + 5).as_deref(), Some(&[][..]));
}

#[test]
fn writes_racing_the_reset_are_in_this_submission_or_the_next() {
    let _hold = hold_ask_tests();
    let memory = Reservation::new(3 * PAGE);
    let addresses = [memory.commit(0), memory.commit(2 * PAGE)];
    let ranges = addresses.map(|at| (at, at + PAGE));
    for byte in 1..=16 {
        let start = std::sync::Barrier::new(3);
        let racing = std::thread::scope(|threads| {
            for at in addresses {
                let start = &start;
                threads.spawn(move || {
                    start.wait();
                    // SAFETY: each writer has a distinct committed page.
                    unsafe { (at as *mut u8).write_volatile(byte) };
                });
            }
            start.wait();
            ask_watch_reservations(&ranges).0
        });
        ask_watch_reservations(&ranges);
        for at in addresses {
            let (_, seen) = asked(at, at + PAGE).expect("cached");
            assert_eq!(seen.len(), 1);
            assert!(seen[0].1 >= racing, "the store escaped both resets");
        }
        let first = addresses[0] / PAGE;
        assert_eq!(kernel_written(first, addresses[1] / PAGE + 1).as_deref(), Some(&[][..]));
    }
}

#[test]
fn overlapping_copies_of_a_mapped_view_still_observe_alias_writes() {
    let _hold = hold_ask_tests();
    let (section, view, alias) = super::tests::two_views(PAGE);
    let ranges: Vec<_> = (0..32).map(|i| (view + i * 64, view + i * 64 + 64)).collect();
    assert!(guard(view, view + PAGE).is_some());
    let (_asked, calls, _) = ask_watch_reservations(&ranges);
    assert_eq!(calls, usize::from(force_view_ask()));
    assert!(asked(view, view + PAGE).is_none());
    // SAFETY: the other writable view faults into the existing write guard.
    unsafe { (alias as *mut u8).write_volatile(1) };
    assert_eq!(guard(view, view + PAGE), Some(vec![view / PAGE]));
    super::tests::drop_views(section, &[view, alias], PAGE);
}

#[test]
fn a_piece_crossing_the_allocation_cannot_hide_a_watched_piece_inside_it() {
    let _hold = hold_ask_tests();
    let memory = Reservation::new(2 * PAGE);
    let at = memory.commit(PAGE);
    let first = memory.0 / PAGE;
    // SAFETY: the write is in the second committed island.
    unsafe { (at as *mut u8).write_volatile(1) };
    let (now, _, _) = ask_watch_reservations(&[(memory.0, memory.0 + 3 * PAGE), (at, at + PAGE)]);
    assert!(asked(memory.0, memory.0 + 3 * PAGE).is_none());
    let (_, seen) = asked(at, at + PAGE).expect("the piece inside the allocation");
    assert_eq!(seen, vec![(first + 1, now)]);
}

#[test]
fn even_a_completely_dirty_answer_fits_in_one_call() {
    let memory = Reservation::new(PAGE);
    let first = memory.0 / PAGE;
    for offset in (0..PAGE).step_by(KERNEL_PAGE) {
        let at = memory.commit(offset);
        // SAFETY: one ordinary store in each committed kernel page.
        unsafe { (at as *mut u8).write_volatile(1) };
    }
    let pages = kernel_written(first, first + 1).expect("watched");
    let bits = pages.iter().fold(0u16, |mask, (_, part)| mask | part);
    assert_eq!(pages.len(), 1);
    assert_eq!(bits.count_ones() as usize, PAGE / KERNEL_PAGE);
    assert_eq!(kernel_written(first, first + 1).as_deref(), Some(&[][..]));
}

#[test]
fn cached_answers_keep_holes_and_reservation_boundaries() {
    let mut ahead = Vec::new();
    keep_requested(&mut ahead, &[(1, 3), (3, 6), (7, 10)]);
    keep_requested(&mut ahead, &[(8, 9), (9, 11)]);
    keep_requested(&mut ahead, &[(11, 12)]);
    let mut stored = Ahead::new();
    stored.set(ahead);
    for (first, last) in [(1, 6), (7, 10), (9, 11), (11, 12)] {
        assert!(stored.holds(first, last), "{first}..{last}");
    }
    for (first, last) in [(5, 8), (6, 7), (10, 12)] {
        assert!(!stored.holds(first, last), "{first}..{last}");
    }
}

#[test]
fn two_tiny_reads_do_not_walk_a_large_unrequested_gap() {
    let _hold = hold_ask_tests();
    let memory = Reservation::new(32 << 20);
    let pages = [memory.commit(0), memory.commit(31 << 20)];
    let (_asked, calls, kpages) = ask_watch_reservations(&pages.map(|at| (at, at + PAGE)));
    assert_eq!(calls, 2);
    assert_eq!(kpages, (2 * PAGE / KERNEL_PAGE) as u64);
    assert!(asked(pages[0], pages[0] + 4096).is_some());
    assert!(asked(pages[1], pages[1] + 4096).is_some());
}

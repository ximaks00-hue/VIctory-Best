# DynamicBits + parallel texture readback (both engines)

Donor: XaviFortes/VIctory-RDNA `2c5a395` (GPL-3.0-or-later). Commits `13e1f5e` (packed `DynamicBits` free-list and batched `release_dynamic_many`) and `e4250eb` / `af65a79` (parallel `texback::land_many`, thread-local scratch, narrower ticket lock, borrow flight backs). Targets: `engine-amd/crates/victory-gpu` and `engine/crates/victory-gpu`.

No new switch. Play Safe, `-Port`, and `rdna-preset.json` are unchanged. `VICTORY_TEXTURE_BACK` / `VICTORY_TEXTURE_BACK_MODES` defaults are unchanged, including XOR water addressing.

## Landed

### DynamicBits

The dynamic-slot free-list is a packed `u64` bitset (`DynamicBits`) instead of a per-slot `Vec<bool>`. Search, mark, and clear walk 64 slots per word. `HostHeap::dynamic` still refuses when `free` is short or `too_long` already failed a table of that length.

Batched give-back came with that commit. A list's slots are released in one lock per contiguous run of the same title heap **and** Best's heap identity (`HostHeap::id`). A stale identity still frees nothing. `release` remains the one-range entry the descriptor tests call.

Best-only AMD state is untouched: PORT_GUARD Claims, range Mapping, STALE_KEEP, stride shadows, null-template caches (those are not in this slice).

### Parallel `texback::land_many`

`land` keeps a thread-local scratch buffer and holds the ticket lock only across the title write, re-checking the ticket before `copy_mapped`. `land_many` drops an earlier readback of the same `(at, end)` in a flight and, when the remaining ranges do not overlap, tiles them in parallel. Overlap stays sequential.

Call sites: a waited list still lands through `read_backs` (now `land_many` for that list, then buffer read-backs). A late flight gathers every list's texture backs in order, lands them once, then lands buffer read-backs per list. COM resources stay on the deferred guard until landing finishes (`af65a79`).

AMD uses the existing view worker pool (`crate::land::each_view`, `VICTORY_VIEW_THREADS`, default 4). NVIDIA has no `land` module, so it uses a scoped set of up to that same width.

## Deferred

- **BufferSweep per-part cached spans** (`f8eb38d`). Separate `draw.rs` rewrite (part span cache, dirty parts, deduped slot updates), not a small neighbor of this slice. AMD `BufferSweep` is still passes + `HeapRanges` + `unwatched`. NVIDIA has no `BufferSweep`.
- **Null descriptor templates / `slot_state`** (`8abd367`, `dc1675b`). Not required by `DynamicBits`. They also edit `watch.rs`.
- **`ask_once` / `ASK_SPREAD` / journal shard rewrite.** Not required.
- **`rdna-preset.json`**, and any default that turns `PORT_GUARD`, `PORT_BUFFERS`, `PORT_JOURNAL`, `RESIDENCY`, or `INPLACE=2` on.
- **`Ahead::take` `#[cfg(test)]`** from `b2917b4` (still called from Best `ask_rest`).

## Checks

`cargo check -p victory-gpu --message-format=short` with `CARGO_TARGET_DIR=C:\vt-amd` (AMD) and `C:\vt-nv` (NVIDIA): both finished clean.

Tests, both engines: `dynamic_bits_finds_runs_and_counts_clears`, `dynamic_slots_are_given_back_only_to_the_heap_that_took_them`, `dynamic_slots_are_held_until_released`, AMD `dynamic_search_can_find_a_run_across_the_cursor`, NVIDIA `dynamic_slots_populate_and_clear_stride_table`, and `texback` `only_readbacks_for_changed_allocations_are_invalidated`. All passed. No commit.

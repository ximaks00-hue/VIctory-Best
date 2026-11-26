# DexNom guest writeback (gap-audit open rank 8)

**Verdict: production port still skipped. Test-only interval math landed.** A `VICTORY_WRITEBACK=1` (default off) slice still cannot land without rewriting memory ownership in `watch.rs`. `watch.rs` is unchanged. There is no production `mod writeback` and no `VICTORY_WRITEBACK` gate.

**Landed (step 1 only).** NVIDIA worktree `d:\GTA 6 inD3X\vt-wb-tests`, branch `feat/writeback-interval-tests`, base `d53c03c` (`d53c03cf1c382187c5de1ee97857cc2896a71ea3`). Commit `1185d42` (`1185d4236a06534f98913a3f09aa22618cf25c0a`, “gpu: test DexNom writeback interval math without guest stores”).

`#[cfg(test)] mod writeback_math` in `crates/victory-gpu/src/lib.rs`. `Changes`, `Owners::current` / `declare`, `needs_new_snapshot`, and `publish_with` live only in that module. `publish_with` copies surviving bytes into a caller-supplied buffer. It does not call `watch` or `host`. The overlap test is a local copy of DexNom `host::touches`, not a call into `host`. This does not protect the game.

`cargo test -p victory-gpu --lib writeback` with `CARGO_TARGET_DIR=C:\vt-eng`: 3 passed (`a_late_bvh_write_cannot_replace_the_cpu_object_in_a_reassigned_page`, `overlapping_mapping_changes_preserve_the_latest_owner_on_each_span`, `fresh_snapshots_only_wait_on_unpublished_writes_to_reassigned_bytes`).

Credit: **DexNom/VIctory** (`d:\GTA 6 inD3X\VIctory`). Donor file `crates/victory-gpu/src/writeback.rs` and its call sites. Compared with **VIctory-Best** NVIDIA `engine/` at the time of the design note, HEAD `a9a056cd2ab0c031bd2fad51aa6bcfab9152bafe` (`a9a056c`, “gpu: synchronous decoration-bake uploads”); the test slice is based on later HEAD `d53c03c`. Gap audit open rank **8** (`docs/_gap_audit.md`) still says do not add production `mod writeback`.

This is not the shader comment `only_the_written_root_uavs_need_a_guest_writeback` in `victory-shader`. That names which UAVs are stored. This plan is the GPU-crate owner filter that decides which of those stored bytes may be copied back into guest memory after a physical remap.

## What the donor does

A fence can complete after the title has unmapped guest bytes and reused the virtual address for different physical pages. The in-flight shader snapshot still holds the old object. Copying it back overwrites the CPU object that now lives there (the donor test is a late BVH write into a reassigned 64 KiB page).

`writeback` keeps:

- The submission number that had already **started** when each guest interval’s physical backing changed, and the latest submission whose publication has **finished**.
- Per shadow, the later submissions that declared that shadow and those ranges, so a newer flight may still publish the bytes it actually submitted.
- A pin of the guest range for the duration of the CPU store, so a remap cannot land between the “is this span still the same backing?” check and `write_mapped`.

Finished submissions drop out of the interval map. A span with no remap since the oldest landing flight publishes the whole buffer, which is today’s Best behavior.

## Symbols

### Donor module `victory-gpu/src/writeback.rs`

| Symbol | Role |
| --- | --- |
| `starting(number)` / `published(number)` / `changed_since(number)` | Submission clock. `starting` is stored **before** late-wait checks. `published` is `fetch_max` after a landing’s last flight. |
| `Changes` | `BTreeMap<usize, (end, started)>` of disjoint guest intervals, plus `retired` (finished submission). `split`, `record`, `intersects_pending`. |
| `remapped(range)` | Records `STARTED`/`PUBLISHED` against that range. Bumps `LAST_CHANGE` only when a submission is still unpublished. |
| `needs_new_snapshot(from, to, busy)` | True when an unpublished remap overlaps both the refresh span and the in-flight shader-write ranges (`host::touches`). |
| `Owners` | `first` flight plus `LaterWriters`: `BTreeMap<shadow_id, Vec<(submission, Range)>>`. |
| `Owners::single` / `declare` / `current` / `publish` / `publish_with` | `current` returns `None` (whole span still valid) or the surviving sub-ranges. `publish` writes only those, via `watch::writing` + `host::write_mapped`. |
| Diagnostics counter | `stale shader buffer writeback` log under `feature = "diagnostics"`. |

Donor unit tests (same file, not isolated):

- `a_late_bvh_write_cannot_replace_the_cpu_object_in_a_reassigned_page`
- `overlapping_mapping_changes_preserve_the_latest_owner_on_each_span`
- `fresh_snapshots_only_wait_on_unpublished_writes_to_reassigned_bytes`

`publish_with` always calls `watch::title_memory_reading_range`, `watch::writing`, and `host::write_mapped`. The BVH test depends on `write_mapped` storing into a real `Vec`.

### Donor neighbors the module cannot live without

| Symbol | File | Role |
| --- | --- | --- |
| `PhysicalSpan`, `physical_spans`, `physical_changes` | `inplace.rs` | Diff old vs new section/offset over a virtual range. A temporary unmap that restores the same backing is **not** a change. Test: `physical_replacement_keeps_the_unchanged_neighbors_of_a_split_view`. |
| `Mapping`, `title_memory_reading_range`, `title_memory_remapping_range`, `Remapping` | `watch.rs` | Per-range readers. `Remapping` snapshots `physical_spans` on take and, on drop, calls `physical_changes(..., writeback::remapped)`. |
| `writeback_owners` | `host.rs` | First finished `Flight` is `Owners::single`; later flights `declare` only if `changed_since(first)`. |
| `hand_back`, `relay_hand_back` | `host.rs` | Extra `&Owners` argument. |
| `Host::card_back`, `relay_captured` | `host.rs` | Same. |
| `Host::submit_part` | `host.rs` | `writeback::starting(STARTED + 1)` under the submission lock, **before** `settle` / `late_blocked`. |
| `relay_land`, sync settle, sync `execute` tail | `host.rs` | `published(last)` beside `FINISHED`. Sync path uses `Owners::single(this_submission)`. |
| `blocked_by` `Step::Refresh` / `Step::GpuWrite` | `host.rs` | `needs_new_snapshot` against **buffer** writes; texture writes still stall. Donor `PendingWrites` splits `buffers` and `textures`. |
| `Shadow::copy_back_with`, `relay_merge`, `card_merge`, `card_merge_relay` | `shadow.rs` | Guest store is `owners.publish(self.id, …)` instead of `watch::writing` + `write_mapped`. |
| `Shadow::id` | `shadow.rs` | Key in `LaterWriters`. |
| `host::touches` | `host.rs` | `pub(crate)` on the donor. |
| `mod writeback` | `lib.rs` | |

## Call graph (donor)

```text
title_memory_remapping_range(range)
  snapshot physical_spans
  …runtime maps / unmaps…
Remapping::drop
  physical_changes(old, new) → writeback::remapped
    Changes::record(range, STARTED, PUBLISHED)

Host::submit_part
  writeback::starting(next submission number)     // before late_blocked
  late_blocked → blocked_by
    Refresh | GpuWrite → needs_new_snapshot(span, written.buffers)

sync execute tail
  Owners::single(this_submission)
  card_back → Shadow::card_merge → Owners::publish
  hand_back → Shadow::copy_back_with → Owners::publish
  writeback::published

relay_land / late settle (several flights)
  writeback_owners(flights) → declare(later, shadow.id, ranges)
  card_back / relay_captured → card_merge_relay → publish
  relay_hand_back / hand_back → relay_merge / copy_back_with → publish
  writeback::published(last flight)

Owners::publish
  title_memory_reading_range(guest span)   // pin until the stores finish
  Changes::current → surviving sub-ranges (or the whole span)
  for each: watch::writing + host::write_mapped
```

`publish` returns the byte count actually stored. Remapped bytes with no newer declaring submission are withheld.

## Best at `a9a056c` (why this is not a flag)

Best already has submission numbers (`host::STARTED` / `Flight::number` / `Sent::number`), `hand_back`, `relay_hand_back`, `card_back`, `copy_back` / `copy_back_with`, `relay_merge`, `card_merge`, `card_merge_relay`, `watch::writing`, and `host::write_mapped`. It does **not** have an owner filter. Every differing guest span is stored in full.

### Blocking conflict: `watch.rs` ownership

| | DexNom | Best `a9a056c` |
| --- | --- | --- |
| Mapping lock | `Mutex<Mapping>` with one changing `Range` and a list of reader ranges | Process-wide `RwLock<()>` |
| Read pin | `title_memory_reading_range(range) -> Reading(Range)` | `title_memory_reading() -> Reading(RwLockReadGuard)` |
| Try pin | `title_memory_reading_now(range)` | `title_memory_reading_now()` (no range) |
| Remap guard | `title_memory_remapping_range(range)` waits only for overlapping readers; stores previous `physical_spans` | `title_memory_remapping()` takes the write lock for the whole change; `Remapping` is `(RwLockWriteGuard, Instant)` |
| On remap drop | `physical_changes` → `writeback::remapped` | Frame-log timings only (`framelog::T::RemapUs`) |
| `title_memory_remapped` | descriptor + `views_gone` + `title_memory_freeing` + guard bits | Also `backreads::remapped`, `texback::remapped`, then the same guard cleanup |
| Extra Best-only watch state | not in the donor drop path | `PUBLISHED` bits, `light_kept`, `page_writes` / `title_memory_written`, `title_memory_committed` / `absent_mode` |

`Owners::publish` is correct only if the pin and the physical diff share one protocol. Best’s lock cannot express “pin this span” or “this virtual range changed section/offset.” Feeding `writeback::remapped` from `title_memory_remapped(at, len)` would treat a temporary unmap-and-restore as a backing change (DexNom’s `physical_changes` test exists to reject that) and would not hold the mapping lock across the CPU store.

Using today’s `title_memory_reading()` inside a gated `publish` does not avoid the rewrite. Best holds that write lock for the **entire** map/unmap/commit sequence. Every shader writeback would then share the global mapping lock with every in-place read (`detile`, staging refresh). That is a new ownership protocol, and it still would not know which physical pages moved.

`watch/submission_tests.rs` (`writes_racing_the_reset_are_in_this_submission_or_the_next` and the reservation tests) locks this file’s journal/guard behavior. A mapping-model edit is a regression surface even with the env gate off, because the lock type and `Remapping` drop run on every remap.

### Other conflicts (still too wide for a gated slice)

1. **`inplace.rs`.** `views` is `BTreeMap<usize, (usize, usize, u64)>` on both sides, so `physical_spans` / `physical_changes` could be added as pure functions. Best `Views` has no DexNom `readbacks` field. The functions are useless until `Remapping` snapshots them, which is the watch rewrite above.

2. **`host.rs` publish API.** Best `hand_back(&[Declared])`, `relay_hand_back(&[Declared])`, and `card_back(plan, submitted, seen)` take no owners. Donor threads `&Owners` through all three plus `relay_captured`. `host::touches` is private on Best (`fn touches`), `pub(crate)` on the donor.

3. **`host.rs` flight line.** Best `Line.written` is one joined `Vec<(usize, usize)>`. Donor `PendingWrites` splits shader **buffers** from **texture** destinations and has `opaque_completion`. Best `Flight` stores `texture_back_ranges`; donor `Flight` stores `texture_writes`, `opaque_completion`, texture uploads, and replay preludes. `writeback_owners` only needs `Flight::number` and `Flight::back`, which Best has, but the stall hook does not fit the flat `written` vec.

4. **`blocked_by`.** Best ignores `Step::Refresh`, `Step::GpuWrite`, and `Step::Host`. It also has `fill_ahead` exceptions for copies and fills that the donor’s `blocked_by` in the writeback slice does not. Donor `Refresh`/`GpuWrite` calls `needs_new_snapshot` and can return `WHY_READ`, which settles in-flight work. That changes late-wait policy on the submission path (`submit` around `a9a056c`’s `late_blocked` / `stale_under_flights`), not only the copy-back store.

5. **Submission clock placement.** Best assigns `this_submission = STARTED.fetch_add(1)` **after** settle, sweep, and `descriptor::make_waiting`, then `stamp_show_wave` and `shadow::preparing`. Donor calls `writeback::starting(STARTED + 1)` **before** settle, and keeps a separate `STARTED`/`PUBLISHED` pair from `host::STARTED`/`FINISHED`. A remap during preparation must be charged to the submission that has not been numbered yet. Bolting the call onto Best’s later `fetch_add` misses that window; moving the number earlier races `SHOW_AFTER` / `preparing`.

6. **`shadow.rs` stores are not one call.** Best `copy_back_with` writes **sub-runs** from `back_piece` (`write_mapped` per run) after `shaders_write` and `watch::writing`. Donor `copy_back_with` merged the whole first-to-last differing stretch and then `owners.publish` once. Best `relay_merge` and `card_merge_relay` may return early through `put_back_own` (`VICTORY_BACK_OWN_VIEW`) **without** `write_mapped`. Best also runs `merge_race` and, under diagnostics, `backreads::{reading_as, before, stored}`. Replacing the store with `publish` drops those paths; wrapping only `write_mapped` leaves `put_back_own` able to plant the stale object. `register_buffer` on Best carries `read_only` and has no donor `BUFFER_GENERATION` / `memory::ownership_changed`.

7. **Signature blast radius.** `copy_back` on Best is `copy_back_with(address, len, None)`. Adding `owners` changes every caller (`hand_back` wide and narrow, card fetch, relay). A default-off branch inside those functions still changes the signatures and the merge order unless the off path is a byte-for-byte copy of today’s store. That is the half-break this note refuses.

## Why the gate does not make it surgical

`VICTORY_WRITEBACK=0` can no-op `remapped` / `publish` only after the calls exist. The calls exist only after:

- `Remapping` learns ranges and physical snapshots (watch ownership),
- four shadow merge functions take `Owners` (or a branch that duplicates today’s `write_mapped` / `put_back_own` / `merge_race` / `backreads` sequence),
- `hand_back`, `relay_hand_back`, and `card_back` grow an argument,
- `blocked_by` grows a new settle reason for refreshes.

With the flag off, `title_memory_remapping` would still be a different type, and every copy-back would still pass an `Owners` value through code that today does not have one. That is a memory-ownership rewrite with a kill switch, not a low-conflict slice. Rank 1–6 ports were additive hooks. This one replaces the pin that keeps guest addresses stable while the CPU writes them.

## Minimal first slice (later; not this change)

Do not start with `writeback.rs` wired to `hand_back`. The first slice that stays honest:

1. **Pure interval engine, no guest stores. Landed** as `1185d42` on `feat/writeback-interval-tests` (see the top of this note). `Changes`, `Owners::current` / `declare`, and `needs_new_snapshot` sit in `#[cfg(test)]` `writeback_math`. `publish_with` writes a caller-supplied buffer and does not call `watch` or `host`. The three donor tests run against that buffer. Best `watch.rs` stays untouched. This proves the interval math and does not protect the game.

2. **Physical diff, still unwired.** Port `PhysicalSpan`, `physical_spans`, `physical_changes`, and `physical_replacement_keeps_the_unchanged_neighbors_of_a_split_view` into `inplace.rs`. `views.views` matches. Do not call it from `Remapping`. Do not add `readbacks`.

3. **Only then, one ownership change.** Replace Best’s `RwLock<()>` mapping protocol with DexNom’s range `Mapping`, keep Best’s `PUBLISHED` / `light_kept` / `page_writes` / `backreads` / `texback` side effects inside the new `writing` and `title_memory_remapped`, and on `Remapping` drop call `physical_changes` → `writeback::remapped`. Re-run `watch/submission_tests`. This step is the conflict; it is not optional and it is not “flag off = old lock.”

4. **One store path, flag default off.** Thread `Owners` into `copy_back_with` only (sync `hand_back`). On the off path, keep today’s `back_piece` runs, `shaders_write`, `watch::writing`, `merge_race`, and `write_mapped` with no extra argument observable behavior. On the on path, `publish` must be the only guest store for that function, and it must pin `title_memory_reading_range`. Leave relay, `card_merge`, `card_merge_relay`, and `put_back_own` on the old path until step 4 is green — document that `VICTORY_BACK_OWN_VIEW=1` and `VICTORY_RELAY=1` still plant stale bytes.

5. **Stall hook last.** Split `Line.written` into buffer vs texture ranges (or pass buffer ranges into `needs_new_snapshot` without disturbing `fill_ahead`). Call it from `Refresh` / `GpuWrite` only when the flag is on. Place `writeback::starting` in the same window as today’s pre-settle preparation, without moving `stamp_show_wave`.

6. **Validation when a later port exists:** `cargo test -p victory-gpu --lib writeback` and `cargo test -p victory-gpu --lib submission_tests`, `CARGO_TARGET_DIR` outside the repo. Then the relay and card-merge functions. No game run is required for steps 1–2; steps 3–5 need the watch regression tests even with the flag off.

Until step 3 is an explicit, reviewed watch change, do not add `mod writeback` to `engine/crates/victory-gpu/src/lib.rs`.

## Out of scope

AMD `engine-amd/` (same layer; do NVIDIA ownership first). UMA / `VICTORY_LAZY_REMAP` (kelvaroq 0062/0063, still deferred). Shader UAV root selection. Launcher presets.

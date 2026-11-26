# Marvisak watch chain — both engines

Surgical port of three Marvisak-VIctory watch commits. GPL-3.0-or-later. No game files. No commit.

**Credit:** Marvisak-VIctory (`d:\GTA 6 inD3X\Marvisak-VIctory`), `crates/victory-gpu/src/watch.rs` and `shadow.rs`.

Donors:

| Commit | Issue | What it changes on Marvisak |
| --- | --- | --- |
| `384b0c0` | #2239 | `changed` saves armed-page bytes, then opens the fault range and its aliases |
| `106377d` | #2377 | `Tracked::refreshed` lays a partial refresh over `Tracked::saved` |
| `136e39d` | #2455 | `guard_aliases` returns pages whose other mapping could not be guarded; `take` / `taken` leave those changed and keep saved bytes |

`dead_on_edge` / `fill_phis` were not touched.

## Best model

Both Best `Tracked` types are a range plus a journal of write-watch askings (`seen: Mutex<BTreeMap<usize, u64>>`). They are not Marvisak's `Changed` + `Saved` (armed runs, per-page byte boxes, dirty bit, `arm` / `saved` / `refreshed` / `copy_back_marked`).

Shader copy-back compares a submission snapshot (`Shadow::before`), taken when a range is declared, not bytes saved at the first fault. `Shadow::update` does not copy title bytes under a pending shader-write range. `Shadow::merge_under_writes` already writes title bytes into both the copy and that snapshot.

Transplanting `Saved` / `copy_back_marked` would replace that path. It was not done.

AMD already had the two behaviors that map onto its guard lock: `cover` drops `clean` when `protect_alias` fails (kernel range, claim, or `VirtualProtect`), and `unguard` clears clean / published bits for every block before the first `VirtualProtect`. `PORT_GUARD` Claims / BUSY / RwLock, Notes64, DexNom range `Mapping`, and `came_back` / `CHANGES` are unchanged. The existing test is `what_the_kernel_writes_through_is_not_guarded_for_another_view`.

## Per item

| Item | NVIDIA | AMD |
| --- | --- | --- |
| Pre-guard bytes (`384b0c0`) | **Partial.** `open` / `release` / `views_mapped` clear clean and `PUBLISHED` for the range and its aliases before any `VirtualProtect`. **Blocked:** no per-fault byte save. Nothing in Best reads those bytes; copy-back uses the submission snapshot. | **Already.** `unguard` marks every block, then changes protection. Same byte-save blocker. |
| Armed-page alias / partial refresh (`136e39d` saved bytes, `106377d`) | **Blocked.** No `Tracked::saved` / `refreshed` / `arm`, no `copy_back_marked`. `merge_under_writes` already updates the snapshot for bytes merged under a pending range. | **Blocked.** Same. `cover` is the alias half of #2455, not the saved-byte half. |
| `guard_aliases` (`136e39d`, #2454/#2453 lineage) | **Landed** in `engine/.../watch.rs`. `guard_aliases` returns blocks whose other mapping `protect_alias` could not make read-only. `protect` takes those out of `clean`. A later asking of a block that is still read-only and aliased calls `protect` again, so it stays changed until the other mapping can be guarded. Test: `an_alias_that_cannot_be_guarded_leaves_the_page_changed`. | **Already** in `cover`: failed `protect_alias` removes `clean`. Busy mappings stay open via `kernel_writing` / `left_alone` (Claims / BUSY kept). |

NVIDIA `writing` stays a one-shot open. File reads still rely on the title's `ReadFile` retry (`files.rs`). Holding a busy range across the kernel write is AMD's `kernel_writing`, not this splice.

Donor tests `a_busy_alias_leaves_the_page_changed_and_keeps_saved_bytes` and `partial_refresh_under_marked_range_updates_saved_bytes` do not compile here: they call `arm`, `saved`, `copy_back_marked`, and `writing(...) -> Writing`.

## Files

- `engine/crates/victory-gpu/src/watch.rs` — `guard_aliases`, `protect_alias -> bool`, `release`, alias re-check in `guard_at`, test
- `engine-amd/crates/victory-gpu/src/watch.rs` — comments only on `cover` and `unguard` (behavior already present)

## Check

`CARGO_TARGET_DIR=C:\vt-eng` / `C:\vt-amd`, from each tree:

```text
cargo check -p victory-gpu --message-format=short
```

Both finished `dev` with no errors.

NVIDIA `cargo test -p victory-gpu --lib -- an_alias_that_cannot_be_guarded a_write_through_another_view a_view_mapped_beside a_write_is_reported_at_every a_write_told_at_one_view`: 5 passed.

AMD `cargo test -p victory-gpu --lib -- what_the_kernel_writes_through_is_not_guarded bits_go_at_every_view`: 2 passed. `shadow.rs` was not changed; no new shadow test.

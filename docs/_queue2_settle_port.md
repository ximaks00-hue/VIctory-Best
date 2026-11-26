# queue2 default and fence-settle retries (NVIDIA engine)

Gap-audit ranks **10** and **13**. GPL-3.0-or-later, same terms as both trees. No game files.

Worktree `d:\GTA 6 inD3X\vt-eng-queue2-settle`, branch `feat/queue2-settle-fence`, off engine `main` `71b652d` (*gpu: opt-in read-only copies in a GPU upload heap*).

## Commits

| Piece | Commit | Result |
| --- | --- | --- |
| kelvaroq `0040` queue2 default | `d896a65db82ab0b70d55de73ddf64e6f1f5e4663` | landed |
| cool_fox `settle_for_fence` retries | `aadb5aeba6e7e8df746515f49e64e226894d6bae` | landed |

## 1. `VICTORY_QUEUE2` default 3

Source: `kelvaroq/native/patches/0040-async-submit-defaults.patch` (`queue2::bits` only; the async-submit half of that patch is already default-on).

`crates/victory-gpu/src/queue2.rs`: unset `VICTORY_QUEUE2` is `unwrap_or(3)` (bit 1 fetches, bit 2 uploads). `=0` is still off, and any other parsed value is masked with `& 3`. `Host::card_before` no longer says the bit is off by default.

`scripts/play-best.ps1 -Safe` sets `VICTORY_QUEUE2=0` (NVIDIA-only; AMD has no such variable). That launcher edit is outside the engine commits. A non-Safe launch does not set the variable, so a binary from this branch uses 3.

## 2. Dynamic-slot retry after one fence settle

Source: `d:\GTA 6 inD3X\cool_fox\crates\victory-gpu\src\draw.rs` at the DoubleGhosty snapshot `f4b48ad`. The bug-journal line (2026-11-25, 21:30–22:28) adds one `settle_for_fence()` retry in `draw.rs` when NVIDIA’s dynamic descriptor heap is full of slots still named by flights in the air. `release_tables` on completion is already on this tree (`6726fb8`); the retry is what asks again after those flights land.

Three call sites, same shape as cool_fox (`host.dynamic(n).or_else(|| { settle_for_fence(); host.dynamic(n) })`):

- root UAV one-view table
- root SRV one-view table
- fresh descriptor table (`host.dynamic(n)`), the path indirect draws and upload tables share

Diagnostics `note_why` / `tally(25)` stay on the failure after the retry. `settle_for_fence` is `settle_now(WHY_FENCE)`, which returns immediately unless `late()` is on, and the existing comment still says not to call it from inside a submission. These sites run while the list is open, before submit.

## Skipped

cool_fox also calls `settle_for_fence` from `flush_for_bake` and the bake-publish arm of `early_textures`. Those functions are not on this engine. The bake-upload port already recorded why (`docs/_coolfox_bake_port.md`). Not copied.

`VICTORY_INDIRECT_REST` was not part of this slice.

## Check

From the worktree, `CARGO_TARGET_DIR=C:\vt-queue2-settle`:

- `cargo check -p victory-gpu --offline` — finished, dev profile.
- `cargo test -p victory-gpu --features diagnostics --lib queue2` with `VICTORY_D3D12_WARP=1` and `VICTORY_CARD_BUFFERS_MIN_MB=1`, variable unset — 9 passed. The host test printed `VICTORY_QUEUE2=3` and 12 fetches plus 12 sends. The refetch test skipped, as its own message says, because `VICTORY_RELAY` was unset.
- Same host test with `VICTORY_QUEUE2=0` — passed on the direct queue alone.
- `fetched_again` with `VICTORY_QUEUE2=3` and `VICTORY_RELAY=1` — passed (2.02 s, including the relay twin of that test).
- `draw::tests` `a_lone_record_opens_a_window_at_the_remembered_step` and `a_bake_draw_names_the_indices_of_its_constants_and_records` — passed.

No game run. The GPU path in the diagnostics tests was the software adapter.

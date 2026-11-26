# Kelvaroq 0064 frame-log counter deltas (NVIDIA engine)

Surgical port of the counter-delta half of fablinoo/kelvaroq patch `0064-monitor` (`kelvaroq/native/patches/0064-monitor.patch`) onto `engine` branch `feat/kelvaroq-0064-monitor`. GPL-3.0-or-later, same terms as both trees. Credit: **kelvaroq**. No game files.

Worktree: `d:\GTA 6 inD3X\vt-k64-eng`, branched from `d53c03c` (`gpu: retry decoration-bake settle before publishing stand-ins`).

## Landed

- `d227270` — `gpu: keep frame-line counter totals for diagnostics sampling (kelvaroq 0064)`
- `crates/victory-gpu/src/monitor.rs`: `log_count`. Off, it is the old `swap(0)`. On, the total stays and the line gets the increase since its own last sample (`saturating_sub` of `fetch_max`), which is kelvaroq's rule so a second reader can sample the same counter without racing a reset.
- Call sites that feed the one-second frame lines, and only those: `copystat::log` (the copy counters), `draw::take_dropped`, `host::card_clock_line`, `list::take_indirect`, `list::take_counts`, `shadow::card_stats` (the seven reset counters; the live copy counts after them are still loads).

`take_counts` is the power-of-two present log in `queue.rs`. It is not a submission decision. With the gate on it still prints the draws and dispatches since the previous line.

## Flag

`log_count` keeps the total only when `enabled()` is set:

- A normal build, `VICTORY_STATS_SHM` unset: **off**. Frame lines still `swap(0)`. This is the play path.
- A `diagnostics` build, variable unset: **on**, matching kelvaroq (`map_or(cfg!(feature = "diagnostics"), …)`).
- `VICTORY_STATS_SHM=0`: **off**, including on a diagnostics build.
- `VICTORY_STATS_SHM` set to anything else: **on**, including on a normal build.

Nothing in present, submit, copy, or pacing reads these counters except to log them. Keeping the totals does not change what the GPU is asked to do. The shared-memory publisher from the donor patch is not in this tree, so the gate only changes whether the line resets the counter.

## Not ported

The rest of `0064-monitor` is the shared-memory recorder (`monitor::Recorder`, `kelvaroq_render::stats_ring`, present-thread publish, `frame_wait` archived stage times, placed-page totals, drop reasons, watch-ask accumulation). This engine has no `stats_ring`, no `frame_wait.rs`, and no `kelvaroq_render::pacing`. `framelog` already diffs its own running totals and does not use these swapped counters. Pulling the recorder in would be a new protocol and a present-path edit, not a gate on the lines that already exist.

## Compile

`CARGO_TARGET_DIR=C:\vt-eng`, from the worktree:

- `cargo check -p victory-gpu --offline` — finished
- `cargo check -p victory-gpu --features diagnostics --offline` — finished (`copystat::log` is diagnostics-only)
- `cargo test -p victory-gpu --lib monitor --offline` — `a_taken_counter_is_reset` and `a_kept_total_reports_the_line_to_line_delta` passed

No game run.

## AMD (not ported)

`engine-amd` `349b897` was not branched. `vt-k64-amd` was not created. The swap sites are the same idea and not the same code:

| Site | NVIDIA `d53c03c` | AMD `349b897` |
| --- | --- | --- |
| `copystat::log` | One `COUNT` array, `swap` per slot | `taken()` sums a swap across per-source buckets. The log text also differs |
| `shadow::card_stats` | Optional `changed_kept` retain; bytes are `CARD_BYTES[0] + WINDOW_CARD_BYTES` | No retain; adds `WINDOW_MAPPED_BYTES` |
| `draw::take_dropped` | Only the swap | Also `dropped_now()`, a live `load` of `DROPPED` |
| `watch::asks_per_frame` | `mem::take` of the journal | No `asks_per_frame` |
| Present log | `framelog` plus `queue.rs` power-of-two line | No `framelog`. Present goes through `behind::on()` |

A delta take on AMD's `dropped_now` or bucketed `taken()` would not be the NVIDIA edit. It needs its own pass.

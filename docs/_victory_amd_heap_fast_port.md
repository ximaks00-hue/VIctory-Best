# victory-amd HEAP_FAST (both engines)

Surgical GPL-3.0-or-later port from **myokex/victory-amd** (`vi-fx3`, `descriptor/host.rs`, `draw.rs`, `host.rs` frame line). No `SYNC_SKIP`, write-watch s2, or `PS_QUAD_READS` in this slice. Uncommitted.

## Problem

The pass that readies heap buffer views for “pick by index” shaders contends on the `made` mutex (`mirror` per slot). On victory-amd run p1 this showed as ~73/178 ms of pass time on that lock.

## Switch

| Var | Default | Effect |
|---|---|---|
| `VICTORY_HEAP_FAST` | off | `=1`: lock-free “already made” check (`made_already`), persistent `HeapViews` spans, 16-pass turn over all slots, `mirror_for_pass` in the heap pass |

## Landed

### `descriptor/host.rs` (both)

- `heap_fast()`, `MADE_ALREADY`
- `made_already`, `mirror_for_pass`, `look_again`
- **`engine/`:** uses existing `made_now` (also `VICTORY_HEAP_LOCKS`); `set_now` in `unmake`
- **`engine-amd/`:** uses existing `quick` (`VICTORY_QUICK_MIRROR` unchanged)

### `draw.rs` (both)

- `HEAP_BUFFER_PHASES[6]`, `HeapViews` state, `heap_views_pass` / `heap_views_fast_pass`
- Fast branch in `State::heap_buffers` after `sync_heaps()`
- **`engine/`:** `heap_refresh`, `heap_pass_ends`; slow path shares refresh/ends helpers
- **`engine-amd/`:** parallel slow path unchanged; fast path respects `aside` refreshes + `buffer_sweep.unwatched`

### Frame line (`host.rs` both)

- Logs pass-by-phase ms + “slots made ready without the lock” when heap passes ran

### Small API

- `View::is_buffer` → `pub(crate)` (heap pass `look_again` path)

## Intentional gaps

| Item | Why |
|---|---|
| **SYNC_SKIP** | Landed separately — `_victory_amd_sync_skip_port.md` |
| **NVIDIA `mirror_record` split** | Donor path; Best still uses inline `mirror` after `made_already` miss |
| **Slow-path phase meters (NVIDIA)** | Only fast path fills phases 1–3; phase 0 includes `sync_heaps` whenever the pass runs |
| **`play-best.ps1` default** | Opt-in only (`VICTORY_HEAP_FAST=1`) |
| **vs `VICTORY_HEAP_LOCKS` (NVIDIA)** | Orthogonal: locks reduce draw-time contention; HEAP_FAST reshapes the buffer pass |

## Verify

```text
cargo check -p victory-gpu   # engine/     — OK 2026-11-26
cargo check -p victory-gpu   # engine-amd/ — OK 2026-11-26
```

## Donor mapping

| Donor | Best NVIDIA | Best AMD |
|---|---|---|
| `made_now` + `set_now` | `made_now` / `heap_locks` | `quick` / `quick_mirror` |
| `HeapViews` in `draw.rs` | `HeapViews` + static `KEPT` | `HeapViewsFast` + static `KEPT` |
| `MADE_ALREADY` meter | same | same |
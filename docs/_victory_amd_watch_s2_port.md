# victory-amd write-watch s2 (both engines)

Surgical GPL-3.0-or-later port from **myokex/victory-amd** (`vi-fx3`, `watch.rs` + host frame-line stats). No `HEAP_FAST` / `SYNC_SKIP` / play-best default changes in this slice. Uncommitted.

## Switches (all opt-in)

| Var | Default | Effect |
|---|---|---|
| `VICTORY_HOLES_KEEP` | off | `=1`: remember Windows’ answer for uncommitted hole runs |
| `VICTORY_HOLES_KEEP_FRAMES` | `8` | TTL (frames) for non-placeholder holes; `0` = placeholders only |
| `VICTORY_OPEN_RUNS` | off | `=1`: one `VirtualProtect` per consecutive guarded run |
| `VICTORY_VIEW_RECHECK` | off | `=N` frames (non-number → 64): skip multi-view protect; make due clean blocks on a turn |
| `VICTORY_JOURNAL_FREE` | off | `=1`: release journal lock during GetWriteWatch (**NVIDIA**); AMD already does via `ASKING` |

## Landed

### `watch.rs` (both)

- `Switches` / `switches()` / `acted` / `FRAMES` / `presented` / `switch_line` / `SWITCH_COSTS[5]`
- `kept_holes` + `KeptHole` (named apart from Best NVIDIA light-refresh `holes: BTreeSet`)
- `hole_end` / `remember_hole` / `forget_kept_holes` / `views_due` / `open_pieces` / `open_run`
- Wired into `guard` / `protect` / `protect_here` / open path / remaps / writes

### `host.rs` (both)

- `watch::presented()` on each presented frame
- Frame line: “the guards' switches per frame …” when any cost > 0

## Best-structure adaptations

| Topic | Adaptation |
|---|---|
| NVIDIA `holes` name | Existing light-refresh set kept; s2 map is `kept_holes` |
| NVIDIA `JOURNAL_FREE` | Implemented on hot `writes_as` path (MutexGuard drop + `in_flight` / `ASKED`); submission `ask_once` / `ask_ahead` stay locked (Best `&mut Journal` style) |
| AMD `JOURNAL_FREE` | Already equivalent via `ASKING`; knob logs once, no code change |
| AMD `OPEN_RUNS` cuts | No `views_between`; `open_run` refuses → block-by-block |
| AMD `VIEW_RECHECK` | Skips `cover()` (alias protect); same due-turn as donor (`block/64 % N`) |
| Stats | Compact `SWITCH_COSTS` (not donor’s full 27-slot `COSTS`) |

## Intentional gaps

| Item | Why |
|---|---|
| **HEAP_FAST / SYNC_SKIP / play-best** | Out of scope (separate ports / Safe defaults) |
| **Donor unit tests** for s2 | Not ported; opt-in + `cargo check` only |
| **NVIDIA ask_once JOURNAL_FREE** | Would require MutexGuard-passing through reservation ask path; deferred |
| **vs `VICTORY_ABSENT_ONCE` / `KNOWN_HOLES`** | Orthogonal; compose when both set |

## Verify

```text
cargo check -p victory-gpu   # engine/     — OK 2026-11-26
cargo check -p victory-gpu   # engine-amd/ — OK 2026-11-26
```

## Donor mapping

| Donor | Best NVIDIA | Best AMD |
|---|---|---|
| `Guards::holes` BTreeMap | `kept_holes` | `kept_holes` |
| `COSTS[22..=26]` | `SWITCH_COSTS[0..=4]` | same |
| `JOURNAL_FREE` / `unlocked` | `writes_as` free path | already `ASKING` |
| `open_here` runs | `open_here` | `unguard` |

# Neptune `VICTORY_CLAMP_BATCH` (NVIDIA)

Surgical port of Neptune_VI in-place clamp windowing. GPL-3.0-or-later. Credit: **zm0kie/Neptune_VI**. No game files. Safe leaves the knob unset.

## Problem

When an earlier shader of a list may write indirect arguments, the clamp must run **in place** after that writer. Without windowing, each such record is its own compute dispatch + barrier pair. Neptune reuses the `VICTORY_INDIRECT_WINDOW` machinery for those in-place clamps when `VICTORY_CLAMP_BATCH=1`.

## Landed

| Tree | Piece |
|---|---|
| `engine/` (NVIDIA) | `victory-gpu` `draw.rs`: `batch()` + `windowed = (windows() \|\| batch())` |
| `engine-amd/` | **skipped** (see below) |

## Env

| Var | Default | Effect |
|---|---|---|
| `VICTORY_CLAMP_BATCH` | unset / off | `=1`: in-place single-record clamps use the window path (up to `WINDOW_MOST`) |

Does not change Safe / Play defaults. Independent of sanitize / `CLAMP_AFTER_WRITER` (those still short-circuit to raw when they succeed).

## AMD skip

`engine-amd` already has **`VICTORY_INDIRECT_BATCH`** (default on): batches all single-record in-place clamps through `crate::indirect::batch`, ending at writers. That covers the after-writer in-place case more thoroughly than Neptune's window reuse. Porting `CLAMP_BATCH` on AMD would be redundant with the default batch path; leave AMD on `INDIRECT_BATCH` only.

## Verify

- `cargo check -p victory-gpu` in `engine/` — see session log
- A/B: unset vs `VICTORY_CLAMP_BATCH=1` with `VICTORY_INDIRECT_WINDOW` off

## Not ported

- Neptune `CLAMPS[3]/[4]` frame-line counters for batch dispatches
- Neptune `clamp_ahead` prelude path (Best NVIDIA has sanitize / after-writer instead)

# Neptune indirect sanitize (both engines)

Surgical port of Neptune_VI `CLAMP_AFTER_WRITER` + `INDIRECT_RAW=3`. GPL-3.0-or-later. Credit: **zm0kiemedia/Neptune_VI**. No game files. No `CLAMP_BATCH` in this slice.

## Problem

Title shaders write indirect argument records; garbage counts hang the GPU. Per-draw clamp is safe but slow. Neptune sanitizes written records once after their writers, then runs them raw; CPU-checked singles (`RAW=3`) also skip the clamp when no shader wrote them.

## Landed

| Tree | Pieces |
|---|---|
| `engine/` + `engine-amd/` | `indirect.rs`: `San` / `SANITIZE` CS / `sanitized` / `learn` / `after_writer` |
| both | `host.rs`: `gpu_ranges` + `with_san` + `shader_written`; budget word 5 empty count |
| both | `shadow.rs`: `gpu_writes` always notes `San::wrote` when after-writer on |
| both | `draw.rs`: `INDIRECT_RAW=2/3` + after-writer raw path before clamp/window |
| `scripts/play-best.ps1` | defaults `VICTORY_CLAMP_AFTER_WRITER=1`, `VICTORY_INDIRECT_RAW=3` |

## Env

| Var | Play default | Effect |
|---|---|---|
| `VICTORY_CLAMP_AFTER_WRITER` | `1` | sanitize after GPU writers, then raw |
| `VICTORY_INDIRECT_RAW` | `3` | `0` clamp all; `2` trust all (hang risk); `3` CPU-sane singles raw |

## Verify

- `cargo check -p victory-gpu` in `engine/` and `engine-amd/` — OK
- In-game: occasional `VICTORY_CLAMP_AFTER_WRITER: a reader fell back to the clamp` (first few misses only)

## Not ported

- Ahead prelude clamp path from Neptune (`CLAMP_BATCH` landed separately — `_neptune_clamp_batch_port.md`)
- Frame-line SAN/RAW3 meter text (counters exist; host caption optional later)

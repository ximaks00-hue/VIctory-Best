# VIctory-Best dual-engine compat check (2026-11-26)

Targets: `engine` @ `a9a056c` (NVIDIA path), `engine-amd` @ `3d8f3fe` (AMD path; user note cited `3a56fe3` — tree was at `3d8f3fe` at check time).  
Build dirs: `CARGO_TARGET_DIR=C:\vt-eng` / `C:\vt-amd`.

## Pass / fail matrix

| Check | NVIDIA `engine` | AMD `engine-amd` |
|-------|-----------------|------------------|
| `cargo check -p victory-gpu -p victory-shader -p victory-hle --locked --offline` | **PASS** (~15s) | **PASS** (~15s) |
| Same with `RUSTFLAGS=-D warnings` | **PASS** (~82s) | **PASS** (~108s) |
| `cargo test -p victory-shader --lib --offline` | **PASS** 226 ok, 3 ignored, 0 failed (~32s test time) | **PASS** 304 ok, 4 ignored, 0 failed (~469s test time) |
| SHOW_AFTER / BAKE / FSR path TODO·FIXME·`unimplemented!` | **PASS** (none in `victory-gpu` draw/descriptor/heap_worker; FSR in `victory-hle`) | **PASS** (same; no `VICTORY_BAKE_UPLOAD` gate — NVIDIA-only by design) |
| `play-best.ps1` env vs code | **PASS** (see below) | **PASS** |
| Fix commits on feat branch | **N/A** — no clear gate/compile regressions found | |

## `play-best.ps1` switch audit

| Switch | Env / behavior | Wired in code? |
|--------|----------------|----------------|
| `-Safe` | Clears async submit, watch reservation, queue2 (NVIDIA); async present (NVIDIA); thin/under-wide/land-echo/hoist/stretch (AMD) | Yes (`VICTORY_ASYNC_SUBMIT`, `VICTORY_WATCH_RESERVATION`, `VICTORY_QUEUE2`, `VICTORY_ASYNC_PRESENT`, `VICTORY_THIN`, …) |
| `-Residency` | `VICTORY_RESIDENCY=1`, `VICTORY_AMBIENT_AIR=1.5`, `VICTORY_LEVELS_ON_DEMAND=1`; NVIDIA also `VICTORY_REBAR_COPIES_MB=2048`, `VICTORY_BAKE_UPLOAD=1`, optional `VICTORY_CACHE_DIR` | Yes in both `residency.rs` / `ambient.rs` / `tiles.rs`; REBAR + bake upload NVIDIA-only |
| `-Bake` | `VICTORY_BAKE_UPLOAD=1` (message says NVIDIA) | Yes in `engine` (`draw.rs`, `descriptor/host.rs`, `heap_worker.rs`); **no reader in `engine-amd`** — env set but harmless no-op on AMD |
| `-Fsr` | `VICTORY_FSR_4K=quality`; needs `VICTORY_FIDELITYFX_DIR` | Yes in `engine-amd/apps/victory` + `victory-hle::fidelityfx`; **not** in NVIDIA `engine` app (script warns) |
| `-RayTracing` | `VICTORY_BVH_BUILDER=1` | Yes (both `pipeline.rs` paths) |

Vendor preset vars in `play-best.ps1` were spot-checked against `grep VICTORY_*` in each tree; no orphan launcher keys found for the listed presets.

## Bugs / gaps (real only)

1. **FSR product gap (documented, not a compile bug):** `VICTORY_FSR_4K` enables the host FidelityFX provider and logs intended render size; title image is **not** patched to native 1440p (`fsr_preset.rs`, `run.rs`). Upscale without that patch is incomplete for in-game 4K — intentional partial port per `_dexnom_fsr_port.md`.
2. **AMD `-Bake`:** sets `VICTORY_BAKE_UPLOAD` though only NVIDIA implements sync decoration bake — launcher comment is correct; not a runtime bug.

No `TODO` / `FIXME` / `unimplemented!` in recently landed SHOW_AFTER or BAKE GPU paths. Only incidental `TODO.md` mention in `victory-hle` `display.rs` (HDR note).

## Pre-existing test ignores (not failures)

- `emit::bitcode::tests::bench_write` (both)
- `emit::lower::tests::a_missing_value_stays_missing_through_two_live_joins` (both; needs `VICTORY_STRICT_JOINS`)
- `emit::valu_tests::v_cvt_f32_f64_rounds_to_nearest_even` (both)
- `emit::probe_tests::probe` (AMD only; tool test)

## Fix commits

None created — `-D warnings` check clean on both trees; no small wrong-gate or missing-`use` issues found in scope.
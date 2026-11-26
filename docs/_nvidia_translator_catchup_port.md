# NVIDIA translator catch-up (Wave B #7–#10)

**Date:** 2026-11-26  
**Donor:** `d:\GTA 6 inD3X\victory-fork` @ `52ac4ec` (GPL-3.0-or-later)  
**Target:** `engine/` (NVIDIA) for #7–#10; AMD #1353 mirrored in a follow-up (COMPILER_GUARD path kept).  
**Policy:** surgical port; Safe defaults unchanged. ASYNC pin / HEAP_FAST / SYNC_SKIP / writeback / ambient left as they are.

## Landed (NVIDIA)

| Rank | Item | Donor | NVIDIA before → after | AMD |
|---|---|---|---|---|
| 7 | Mesh corner `0x1FF` | fork `e4245f3` (PR **#1112**); AMD `77b82c9` (upstream `c0228d9`) | `emit/lower.rs` `emit_indices`: corner mask `0x3FF` → `0x1FF` (9-bit index; edge flags at bits 9/19/29 dropped) | **already** — skipped |
| 8 | Cube LOD / `_cl` | fork `e4245f3` (PR **#1112**); AMD `9a6c829` | `emit/lower.rs` cube `image_sample_d`: `unary(23)` is DXIL log2 (dropped extra `LOG2_E` scale); `sampleLevel` has no clamp, so `_cl` is `max(lod, clamp)` | **already** — skipped. GPU `cube_lod_tests.rs` stays AMD-only (device test, not copied) |
| 9 | Staging cache kill-safe (#1321) | fork `2440c7b`; **mirrored AMD** `0aa61ef` (not the fork truncate) | `victory-pipeline` `cache.rs`: `create_new` on a leftover `.tmp-<pid>-<n>` failed the conversion. Now retries a new name up to 128 times and leaves the stale file | **already** (different fix: retry, not truncate) — skipped |
| 10 | Pipeline panic finish (#1353) | fork `46da5ee` | `pipeline/make.rs`: `make_with` catches a build panic, stores `None`, then signals `DONE` so the worker continues | **mirrored** — AMD `make()` wraps `HostPipeline::new` in `catch_unwind`, then `set` + `notify_all` (native COMPILER_GUARD unchanged) |

## Later

| Rank | Item | Why |
|---|---|---|
| 11 | Card `no_room` retry (#3198) | Landed after this pass, both engines — `docs/_card_no_room_retry_port.md`. |
| 12 | Sampler Phi dual | Landed after this pass, NVIDIA only — `docs/_sampler_phi_dual_port.md`. |

## Verify

```text
cargo check -p victory-gpu -p victory-shader -p victory-pipeline
```

`engine/` with `CARGO_TARGET_DIR=C:\vt-eng`: finished, exit 0.

Also ran (not required): `victory-pipeline` cache tests (7 passed) and `a_panicking_pipeline_is_refused_and_the_worker_continues` (passed). AMD was not checked.

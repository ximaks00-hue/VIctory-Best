# Upstream pull: victory-fork → Best NVIDIA engine

Date: 2026-11-26  
Base Best engine HEAD before pull: `dc2d10c`  
Fork HEAD: `58de9bf` (`fork/main`, merge-base `f6a09d3`)  
Final Best engine HEAD: see `engine/` `git log -1`

## Commits landed (cherry-pick, in order)

| Fork | Landed as | Summary |
|------|-----------|---------|
| `06702fe` | `198153b` | Flights room, dispatch spread (z), blank texture slots, BC7, DS instruments, pipeline deny |
| `ceb9e1f` | `21a02c6` | Parallel texture checks, slowest DS, view-heap timing, `VICTORY_DISPATCH_SPREAD` rename |
| `a20809d` | `6847dc5` | Card/page meters, native pipeline dump (off by default) |
| `58de9bf` | `0fec531` | Mouths / `halves.rs` (#927), SDWA sext, clamp-window & occlusion switches (off), dump tools |

Follow-up commit (compile fixes after pick): engine local — `half_views` on cool_fox table HostShader; `dump_native(0x1c8)` with Best `cached_compute` kept on 0x218.

Skipped: none (all four applied; none empty).

## Conflict hotspots & resolution

### `06702fe`
- **`emit/mod.rs`**: kept Best exports (`LAUNCH_SPACE`, `SLOT_TABLE_STRIDES`, `SLOT_VIEWS*`, `VIEW_*`, …) **and** added fork `USER_DISPATCH_SPREAD`.
- **`emit/valu_tests.rs`**: kept Best cool_fox typed-table helpers/tests; **appended** fork `a_spread_dispatch_runs_each_asked_group_once`.

### `ceb9e1f` / `a20809d`
- Clean auto-merge (no manual conflict).

### `58de9bf`
- **`emit/host.rs`**: kept Best `View::TypedUav` **and** fork `View::HalfUintUav`.
- **`emit/lower.rs` (d16 load/store)**: combined fork `halves` / PR #927 path with Best cool_fox `integer_view` (`SLOT_*_STRIDES`) so both table half-views and bindless integer views work.
- **`device.rs`**: fork wanted `unknown_pipeline<const SLOT>` for 0x1c8 **and** 0x218; Best already has `pipeline::cached_compute` on 0x218 — **kept Best**. Dump stub hardcodes `0x1c8`.

## cool_fox LOD undef (`caec503`)

Already present after picks at the cube/`op == 81` sample site in `emit/lower.rs` (`used_coords = if op == 81 { spatial } else { coords }`). No extra patch needed.

## Compile

```
CARGO_TARGET_DIR=C:\vt-eng
cargo check -p victory-gpu -p victory-shader -p victory-hle
```

Result: **ok** (`Finished dev`).

## Not touched

- `engine-amd`
- No push (Best root and engine remotes left alone)

## AMD surgical port: xtx `9576c45..c9c932c` → Best `engine-amd`

Date: 2026-11-26  
Best AMD base: `1a2f6a4` (ahead 33 / behind 20 of `xtx/main` = `c9c932c`)  
Approach: **no blind merge** of the 20 behind commits; file-level port of gated modules + call sites. Best-local SHOW_AFTER / QUICK_FIND / HEAP_WORKER kept.

### Landed (all **default OFF**)

| Feature | Env flags | What landed |
|---------|-----------|-------------|
| **PORT_CBV** (port 5) | `VICTORY_PORT_CBV=1`; place toggle `VICTORY_PORT_CBV_PLACE` (via `toggled!`, on with port) | New `port_cbv.rs`; shader `constants_raw` + lower paths; descriptor `constant_raw_at` / `constant_twinned`; draw in-place path; shader-cache key; frame log |
| **PORT_GUARD** (port 6, partial) | `VICTORY_PORT_GUARD=1`; `VICTORY_PORT_GUARD_PLAN=0` forces plan on submit thread; `VICTORY_GUARD_HOT` **not** wired | Switch stubs in Best `watch.rs`; **host** wide refresh planning (`list_front` / `join_fronts` / `refresh_spans`) + flush beside-path. **Deferred:** Mutex→RwLock GUARDS, per-block Claims/BUSY, VIEWS kernel skip, hot_rest |
| **PORT_JOURNAL** (port 7, heaps half) | `VICTORY_PORT_JOURNAL=1` | New `port_journal.rs`; descriptor `begin_sync_heaps_after` / `round_after_now` / `round_mark` / `in_shader_heap`; behind queue marks/floors; host heaps wait + `prep_wrote`. **Deferred:** 64-shard journal Notes rewrite in watch |
| **OUTPUT / scale** | `VICTORY_OUTPUT`, `VICTORY_RENDER_SCALE`, `VICTORY_FFX_SCALE`, `VICTORY_UPSCALER` | New `victory-loader::resolution` + `run.rs` `apply_asked` hook |

### cool_fox LOD

Already present in Best AMD `emit/lower.rs` at the cube/level-query site: `let read = if op == 81 { spatial } else { coords };`. No change.

### Deferred (why)

1. **watch.rs PORT_GUARD deep rewrite** (GUARDS RwLock + Claims + VIEWS + hot_rest + port6 stats/tests) — thrash risk vs Best-diverged watch (SHOW_AFTER-era Bits/guards). Prefer a later surgical merge when measured.
2. **watch.rs PORT_JOURNAL Notes sharding** (64 parts + shared noting) — same thrash risk; heaps-records half still works under the same env flag.
3. Donor README/PORT-PATCH reports markdown — skipped (pointer only here).
4. kelvaroq / Belobug — out of scope.

### Compile

```
$env:CARGO_TARGET_DIR='C:\vt-amd'
cargo check -p victory-gpu -p victory-shader -p victory-loader
cargo check -p victory
```

Result: **ok** (`Finished dev`).

### Not touched

- NVIDIA `engine/`
- No push

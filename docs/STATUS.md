# VIctory-Best — product status

**Updated:** 2026-11-27  
**Product face:** `README.md` · **Model:** `ARCHITECTURE.md`

## Readiness

| Area | State | Notes |
|---|---|---|
| Dual backends build | **Ready** | `engine/` + `engine-amd/` via `build-best.ps1` |
| One Play entry | **Ready** | `scripts/Play.ps1` (GameDir contract) |
| Safe-by-default | **Ready** | `-Unsafe` → `ASYNC_SUBMIT=1` |
| GAME_DIR contract | **Ready** | `GameDir.ps1` + LinkExe; shell audit `acb9ad9` |
| GUI over Play | **Ready** | `Best-Launcher.ps1` → Play.ps1 |
| ASYNC default-on UAF | **Fixed** | opt-in `=1` — `5cc0883` / `7527055` |
| Late writeback Owners | **Fixed** (default off) | sync + relay/card-merge + Refresh stall when `VICTORY_WRITEBACK=1` — `_writeback_relay_stall_port.md` |
| AMD range Mapping | **Ready** | per-range pin in `engine-amd` `watch.rs`; `CHANGES` / `came_back` kept — `_amd_range_mapping_port.md` |
| In-game A/B measured | **Not ready** | Dump available; no Best cadence yet |
| ASYNC pin rewrite | **Ready** | Fill own + early Refresh + Detached pins — `_async_submit_pin_port.md` |
| RTV publish race | **Ready** | per-list claim window both engines — `_rtv_ring_claim_window.md` |
| Descriptor hot-path probe | **Ready** | `view`/`tagged_record`/`record_at` via `read_into` — `_descriptor_hotpath_probe.md` |
| PORT_GUARD claims tail | **Ready (AMD)** | Claims/BUSY · GUARDS RwLock · VIEWS skip · GUARD_HOT opt-in — `_port_guard_claims_port.md`; NVIDIA deferred |
| PORT_BUFFERS | **Ready (AMD, opt-in)** | `VICTORY_PORT_BUFFERS=1` above-4 GiB place + GDDR6 keep for big buffers + in-place `place_copy`/`card_steps` — `_victory_rdna_port_buffers_port.md`; Safe/`-Port` off; NVIDIA deferred |
| DynamicBits + land_many | **Ready (both)** | Packed dynamic-slot free-list and parallel texture readback — `_victory_rdna_dynamicbits_land_many_port.md`. No Safe default change. BufferSweep span cache deferred |
| Vertex console_ops | **Ready (both)** | `#UD` fallback after `console_insn` — `_vertex_console_ops_watch_apart_port.md`. `console_insn` loops kept |
| `VICTORY_WATCH_APART` | **Ready** | NVIDIA opt-in, default off. AMD already side-by-side via `Asking`; knob does not add a second claim map |
| Single monorepo GPU crate | **Not ready** | Intent — ARCHITECTURE |
| Root CI | **Not ready** | Nested engine gits |
| Visual parity (shadows/RT GI) | **Partial** | Stand-in raise samples captured sky (`VICTORY_AMBIENT_SKY` default-on with ambient); RT GI still off. `VICTORY_AMBIENT_RT` band opt-in — `_vice_tay_ambient_order_port.md`. Depth-shaded resolve `VICTORY_AMBIENT_DEPTH=1` opt-in, default off — `_depth_shaded_ambient_port.md` |
| In-place indirect order | **Ready** (opt-in) | `VICTORY_PORT_CONSTANTS_ORDER` both engines, default off — `_vice_tay_ambient_order_port.md` |
| victory-amd perf queue (vi-fx3) | **Ready** | PS_QUAD default ON; HEAP_FAST · SYNC_SKIP · watch s2 opt-in — ATTRIBUTION + `_victory_amd_*_port.md` |
| Marvisak shader/watch backlog | **Partial** | `kill_exit` ported; `guard_aliases` in (NVIDIA new, AMD `cover`); pre-guard byte save and armed-page `saved`/`refreshed` blocked; `dead_on_edge`/`konst` blocked; `memory_mark` skip — `_marvisak_shader_watch_backlog.md` · `_marvisak_watch_chain_port.md` |
| kelvaroq memory layer | **Partial** | 0038–0048/0061 in Best; UMA/remap 0062–0063 deferred (thesis); 0064 NVIDIA only — `_kelvaroq_memory_layer.md` |
| NVIDIA translator catch-up | **Ready** | Mesh `0x1FF` · cube LOD/`_cl` · staging retry · pipeline panic (#1353 both) — `_nvidia_translator_catchup_port.md`. Card `no_room` retry (#11, both) — `_card_no_room_retry_port.md`. Sampler phi dual (#12) — `_sampler_phi_dual_port.md` |
| Scarlett / klbf / Percy tails | **Partial** | stretch·overlay·PS_HALVES·GATE_S·PAGE_LIST in; watchdog/FSPX/packs/water/FG out — `_scarlett_klbf_percy_tails.md` |
| GameInput mouse | **Ready (both)** | Kind `0x20` while our window is focused; `VICTORY_GAMEPAD_MOUSE=0` off — `_victory_nvidia_mouse_port.md`. DualSense kept. BAR recipes not ported |
| vilocity histogram / D16 | **Ready (both)** | `VICTORY_GROUP_SYNC_FULL` default list includes `LuminanceFromHistogram`; `VICTORY_D16_BITS` default on. `HALF_VIEWS` already on NVIDIA. `compat/` GPL-2 not copied — `_vilocity_histogram_d16_port.md` |
| flamingo mesh stride + LDS atomics | **Ready (both)** | PSV0 thread count is X×Y×Z; LDS atomics count as reads. Always on (correctness). `_flamingo_skinning_osd_port.md` |
| `VICTORY_OSD` | **Ready (both, opt-in)** | GDI overlay, default off. `-Osd` sets `VICTORY_OSD=1`. F9 cycles. Text `VICTORY_PANEL` kept. GPU °C from `nvml.dll` (blank without it). Card-wide buffer-copy experiment not ported |
| 8 GB play profile | **Ready (opt-in)** | `-Profile 8gb` / `rtx3070`. Safe memory subset. `ASYNC_SUBMIT` / `PORT_GUARD` / `PORT_JOURNAL` / `INPLACE` stay off. `_play_profile_8gb.md` |
| VIni credit checklist | **Scored** | Not merged. `_vini_fork_checklist.md` |

## Backend tips

| Tree | HEAD | Role |
|---|---|---|
| `engine/` | `dcc650d` | NVIDIA |
| `engine-amd/` | `5f9a2c3` | AMD (+ `e87f434` xmem page_table) |
| Best root | `b420491`+ | Product shell |

## Product defaults (`Play.ps1`)

- Vendor: `auto` · Safe: on · Residency: on · Console: Series X (`-SeriesS` opt-in)
- RayTracing / Port / FSR / Profile: off. `-Fsr` is quality; `-Fsr4K quality|balanced|performance` sets `VICTORY_FSR_4K` (needs `VICTORY_FIDELITYFX_DIR`)
- `-Profile 8gb` (alias `rtx3070`): 8 GB card windows + texture room. Safe keeps `ASYNC_SUBMIT` off. Does not set `PORT_GUARD`, `PORT_JOURNAL`, or `INPLACE`. Residency keeps `AMBIENT_AIR`. `docs/_play_profile_8gb.md`

## Blockers to “correct product” complete

1. Playtest loop on dump (`docs/bench.md`)  
2. Optional: monorepo GPU split  

## Explicit non-goals (this milestone)

- Merging NVIDIA/AMD GPU semantics  
- Shipping game files  
- Default-on `VICTORY_PORT_GUARD` / `VICTORY_PORT_BUFFERS` / `VICTORY_INPLACE=2` / WRITEBACK / RAYS (AMD port tails are opt-in only; NVIDIA has no port #6 and no `PORT_BUFFERS`)  

## New donors (2026-11-26) — study in flight

Cloned under `d:\GTA 6 inD3X\`; pinned in `analysis/SOURCES.md`.

| Local | HEAD | Policy |
|---|---|---|
| PercyScarlett | `e44c465` | stretch/overlay in Best; no hold_watchdog / DESER_DUMP |
| ScarlettPort | `424fc91` | via Percy; no FSPX/packs/FAIR_DUE/OWN_UPSCALER (`over.rs` absent) |
| klbf-lab | `0c529ca` / beta `6cce57e` | main: PS_HALVES·NAN_GUARD·GATE_S·PAGE_LIST; beta water/FG/MAX_DIM out |

Landed Scarlett/klbf/Neptune: stretch · PS_HALVES+NAN_GUARD · GATE_S · overlay · sanitize · **STALE_KEEP + TEXTURE_BACK_MODES** · **`CLAMP_BATCH` (NVIDIA)** · **`PAGE_LIST` (both)**.  
Landed victory-amd **`PS_QUAD_READS`** + opt-in **`VICTORY_HEAP_FAST`** + write-watch s2 + opt-in **`VICTORY_SYNC_SKIP`**.  
Landed victory-fork correctness trio **#1320** / **#1336** / **#1324** both engines (`docs/_victory_fork_correctness_port.md`).  
Landed cool_fox @ `776b73e` correctness (both): blendshape `required_initialization` · sparse mip + `TextureReady` · shared `table_extents` — `_cool_fox_init_sparse_port.md` (no PORT/GUARD_HOT/ambient/VIEW_ADDRESSES).  
Landed NVIDIA translator catch-up (Wave B #7–#10): mesh corner `0x1FF` · cube LOD/`_cl` · staging-cache retry (#1321, AMD form) · pipeline panic finish (#1353) — `_nvidia_translator_catchup_port.md`.  
Landed Wave B #11 card `no_room` retry (upstream #3198) in both engines — `_card_no_room_retry_port.md`.  
Landed Wave B #12 sampler phi dual on NVIDIA only — `_sampler_phi_dual_port.md`. AMD already had it.  
Landed VI-BR-PORT `a31b9b1` RT miss + face bake by name, both engines, knobs opt-in except bake names — `_vi_br_rt_miss_bake_port.md`.  
Landed VI-BR-PORT `2f59f1d` `VICTORY_CARD_COMPARE_JOIN` both engines, default on (`=0` one pass each) — `_vi_br_card_compare_join_port.md`.  
Landed Vice-Tay `a252348` `VICTORY_AMBIENT_RT` + `VICTORY_PORT_CONSTANTS_ORDER` both engines, opt-in — `_vice_tay_ambient_order_port.md`. DualSense HID both engines (donor Auto) and NVIDIA `VICTORY_PANEL` (diagnostics, Play default off) — `_vice_tay_dualsense_panel_port.md`. 4070 profile and RTV mismatch logs not ported.  
Landed Belobug depth-shaded ambient resolve (VItoriaBr `d0af132`, CBL `0d6022c`) both engines, `VICTORY_AMBIENT_DEPTH=1` default off — `_depth_shaded_ambient_port.md`. Sky-dome tint and CBL upload scheduler not ported.  
Donor refresh 2026-11-26: see `analysis/SOURCES.md` + `analysis/repos/_donor_refresh_2026-11-26.md`.  
Belobug `rx9070xt` pin **`cd8dfc0`** (was `81ebb7b`): product `-Fsr4K` alias only. Image/HLE already DexNom. Prelude `5d6bd84` deferred — `docs/_belobug_cd8dfc0_triage.md`.  
Landed VIctory-RDNA `PORT_BUFFERS` line (AMD opt-in, Safe off): `b2917b4` / `4487275` / `5e6fec2` / `4c210de` — `docs/_victory_rdna_port_buffers_port.md`. NVIDIA still has no `port` / `place` / `card_steps`.  
Landed VIctory-RDNA `DynamicBits` + parallel `texback::land_many` both engines (`13e1f5e`, `e4250eb` / `af65a79`) — `docs/_victory_rdna_dynamicbits_land_many_port.md`. Preset defaults, null templates, and BufferSweep span cache not ported.  
Landed VIctory-NVIDIA `12b1d16` GameInput mouse (kind `0x20`) both `victory-hle` trees — `docs/_victory_nvidia_mouse_port.md`. On unless `VICTORY_GAMEPAD_MOUSE=0`. DualSense kept. `WINDOWS_BAR_MB` already in Best; play-nvidia BAR auto not ported.  
Landed Vertex `33f26c4` `console_ops` both loaders (after `console_insn`) and NVIDIA `VICTORY_WATCH_APART=1` (default off) — `docs/_vertex_console_ops_watch_apart_port.md`. AMD askings were already side by side (`Asking`). Launcher not ported.  
Adopted victory-unified `e20f64c` RTX 3070 recipe as `-Profile 8gb` / `rtx3070` on `Play.ps1` (Safe memory subset only) — `docs/_play_profile_8gb.md`. No separate launcher, no hardcoded game path.  
VIniVIdiVIci `609765b` credit table scored, not merged — `docs/_vini_fork_checklist.md`.  
Landed flamingo `89e131c` mesh stride (`a6163f2`) and LDS atomic reads (`89e5d6c`) both shader trees, and opt-in `VICTORY_OSD` both GPU trees (Safe off, `-Osd`) — `docs/_flamingo_skinning_osd_port.md`. Runs 237–238 card-wide copies, dump hooks, and Discord were not ported.  


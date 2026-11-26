# VIctory-Best — product status

**Updated:** 2026-11-26  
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
| Single monorepo GPU crate | **Not ready** | Intent — ARCHITECTURE |
| Root CI | **Not ready** | Nested engine gits |
| Visual parity (shadows/RT GI) | **Partial** | Stand-in raise samples captured sky (`VICTORY_AMBIENT_SKY` default-on with ambient); RT GI still off |
| victory-amd perf queue (vi-fx3) | **Ready** | PS_QUAD default ON; HEAP_FAST · SYNC_SKIP · watch s2 opt-in — ATTRIBUTION + `_victory_amd_*_port.md` |
| Marvisak shader/watch backlog | **Partial** | `kill_exit` ported; `guard_aliases` in (NVIDIA new, AMD `cover`); pre-guard byte save and armed-page `saved`/`refreshed` blocked; `dead_on_edge`/`konst` blocked; `memory_mark` skip — `_marvisak_shader_watch_backlog.md` · `_marvisak_watch_chain_port.md` |
| kelvaroq memory layer | **Partial** | 0038–0048/0061 in Best; UMA/remap 0062–0063 deferred (thesis); 0064 NVIDIA only — `_kelvaroq_memory_layer.md` |
| NVIDIA translator catch-up | **Ready** | Mesh `0x1FF` · cube LOD/`_cl` · staging retry · pipeline panic (#1353 both) — `_nvidia_translator_catchup_port.md`. Card `no_room` retry (#11, both) — `_card_no_room_retry_port.md`. Sampler phi dual (#12) — `_sampler_phi_dual_port.md` |
| Scarlett / klbf / Percy tails | **Partial** | stretch·overlay·PS_HALVES·GATE_S·PAGE_LIST in; watchdog/FSPX/packs/water/FG out — `_scarlett_klbf_percy_tails.md` |

## Backend tips

| Tree | HEAD | Role |
|---|---|---|
| `engine/` | `dcc650d` | NVIDIA |
| `engine-amd/` | `5f9a2c3` | AMD (+ `e87f434` xmem page_table) |
| Best root | `b420491`+ | Product shell |

## Product defaults (`Play.ps1`)

- Vendor: `auto` · Safe: on · Residency: on · Console: Series X (`-SeriesS` opt-in)
- RayTracing / Port / FSR: off. `-Fsr` is quality; `-Fsr4K quality|balanced|performance` sets `VICTORY_FSR_4K` (needs `VICTORY_FIDELITYFX_DIR`)

## Blockers to “correct product” complete

1. Playtest loop on dump (`docs/bench.md`)  
2. Optional: monorepo GPU split  

## Explicit non-goals (this milestone)

- Merging NVIDIA/AMD GPU semantics  
- Shipping game files  
- Default-on `VICTORY_PORT_GUARD` / WRITEBACK / RAYS (AMD claims tail is opt-in only; NVIDIA has no port #6)  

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
Donor refresh 2026-11-26: see `analysis/SOURCES.md` + `analysis/repos/_donor_refresh_2026-11-26.md`.  
Belobug `rx9070xt` pin **`cd8dfc0`** (was `81ebb7b`): product `-Fsr4K` alias only. Image/HLE already DexNom. Prelude `5d6bd84` deferred — `docs/_belobug_cd8dfc0_triage.md`.  


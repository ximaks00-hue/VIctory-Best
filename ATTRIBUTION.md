# Attribution

## Engines in this repo

| Path | Upstream | HEAD | Role |
|---|---|---|---|
| `engine/` | victory-fork + VItoriaBr NVIDIA (`reconcile_row_interp`, `SLOT_VIEWS`) | `4c869e9` | NVIDIA Best path |
| `engine-amd/` | 7900XTX + Belobug `cd8dfc0` + victory-fork HEAP_WORKER | `2f3983e` | AMD Best (PORT + VEH + HEAP_WORKER). `cd8dfc0` `-Fsr4K` is a product alias; FSR image stays DexNom |

Both are GPL-3.0-or-later descendants of [Marvisak/VIctory](https://github.com/Marvisak/VIctory).

## Preset sources

- NVIDIA switches (`HEAP_WORKER`, `LOOKUP_CACHE`, `TEXTURE_BACK`): victory-fork measurements (runs 293, 309, README 2026-11-26).
- AMD switches (`THIN`, `CARD_STEPS`, relay, ambient): 7900XTX `scripts/play.ps1`.
- AMD `PORT_CONSTANTS` / `PORT_DESCRIPTORS`: 7900XTX renderer ports 1–2 (opt-in via `-Port`).

## Landed from victory-amd (vi-fx3) — main perf queue

Surgical ports in **both** engines (not deferred). Credit: myokex/victory-amd `aa8399e`.

| Switch | Default | Docs |
|---|---|---|
| write-watch s2: `HOLES_KEEP` / `OPEN_RUNS` / `VIEW_RECHECK` / `JOURNAL_FREE` | opt-in `=1` | `_victory_amd_watch_s2_port.md` |
| `VICTORY_HEAP_FAST` | opt-in `=1` | `_victory_amd_heap_fast_port.md` |
| `VICTORY_SYNC_SKIP` | opt-in `=1` | `_victory_amd_sync_skip_port.md` |
| `VICTORY_PS_QUAD_READS` | **ON** (`=0` off) | `_victory_amd_ps_quad_port.md` |

Remaining low-rank from that tree: `drvwatch` / `INDIRECT_WINDOW_CHECK` / FILL_WAIT knobs. Root zip/png junk — never ship.

## Planned inbound (not merged into engines yet)

- DexNom/VIctory — Setup.cmd / FSR profiles (FidelityFX module absent from fork/7900XTX)
- stellarr-studio/kelvaroq (was fablinoo; same `e062a82`) — 0038–0048/0061 in Best; UMA/remap 0062–0063 + public unified-memory layer deferred; 0064 NVIDIA only (`docs/_kelvaroq_memory_layer.md`)
- XaviFortes/VIctory-RDNA `2c5a395` — AMD opt-in `VICTORY_PORT_BUFFERS` line landed (`b2917b4`, `4487275`, `5e6fec2`, `4c210de`; `docs/_victory_rdna_port_buffers_port.md`; NVIDIA has no `port` / `place` / `card_steps`). `DynamicBits` + batched release (`13e1f5e`) and parallel `texback::land_many` (`e4250eb` / `af65a79`) landed both engines (`docs/_victory_rdna_dynamicbits_land_many_port.md`). `rdna-preset.json` defaults, null templates, and BufferSweep span cache not copied
- edsuuu/VI-BR-PORT `a31b9b1` — `VICTORY_RT_MISS` + ray-only pass skip + face bake by name, both engines (`docs/_vi_br_rt_miss_bake_port.md`). `VICTORY_CARD_COMPARE_JOIN` from `2f59f1d`, both engines, default on (`docs/_vi_br_card_compare_join_port.md`, `analysis/repos/19-VI-BR-PORT.md`). Not copied: `CARD_AWAKE`, `KEYS_FILE`/`ICON`, `SHOW_AFTER` default, dirty-list compact
- TaynanGT/Vice-Tay `a252348` — `VICTORY_AMBIENT_RT` + `VICTORY_PORT_CONSTANTS_ORDER` / `_ALONE` landed both, opt-in (`docs/_vice_tay_ambient_order_port.md`). DualSense HID both engines (donor `VICTORY_DUALSENSE` Auto) and NVIDIA diagnostics `VICTORY_PANEL` (AMD text panel, Play default off) landed (`docs/_vice_tay_dualsense_panel_port.md`). 4070 Play profile and RTV mismatch logs not ported (`analysis/repos/17-Vice-Tay.md`)
- beloooo/VIctory-Belobug-AMD `0603123`..`cd9f78c`, via uiliannn/VItoriaBr `d0af132` and cocainebunnylaboratories/cblvictoryvi `0d6022c` — depth-shaded ambient resolve both engines, `VICTORY_AMBIENT_DEPTH=1` default off (`docs/_depth_shaded_ambient_port.md`). Sky-dome tint, reflection floor, and the CBL upload scheduler not copied
- Batch B 2026-11-27 (triage): proneonn/Vertex, trustno1-coder/VIctory-NVIDIA, voidopcode/vilocity (**native** only; compat GPL-2), realblastex/flamingo, cblvictoryvi, Itsbatt/victory-unified, ka1qux/BRVIctory-ka1qux, KomanderDG88/VIniVIdiVIci, Fayberr/Victory-United — `analysis/repos/_new_donors_2026-11-27b.md`
- proneonn/Vertex `33f26c4` — `console_ops` (`clzero` / `clwb` / `rdpru` / `monitorx` / `mwaitx` / `rdpid` / SSE4a `extrq` / `insertq`) both loaders, GPL-3, called from the `#UD` handler after `console_insn`. NVIDIA `VICTORY_WATCH_APART=1` default off. AMD side-by-side askings were already `Asking`; no second claim table. Launcher not copied (`docs/_vertex_console_ops_watch_apart_port.md`)
- Itsbatt/victory-unified `e20f64c` — Play recipe only (`docs/_play_profile_8gb.md`). `-Profile 8gb` / `rtx3070` sets `CARD_WINDOWS_MB=256` and `TEXTURE_ROOM_PERCENT=95`, and on `-Unsafe` NVIDIA replaces the 1280 MB / 64 KB buffer widen with 1024 MB / 1 MB. Safe does not set `ASYNC_SUBMIT`, `PORT_GUARD`, `PORT_JOURNAL`, or `INPLACE`. No engine code copied. Hardcoded `E:\gta` launcher not copied
- KomanderDG88/VIniVIdiVIci `609765b` — credit-table checklist only (`docs/_vini_fork_checklist.md`). The bag was not merged
- voidopcode/vilocity `e9b8699` **native only** — `VICTORY_GROUP_SYNC_FULL` (exposure histogram and the donor's other full-sync names) and `VICTORY_D16_BITS` default on, both engines (`docs/_vilocity_histogram_d16_port.md`). **`compat/` is GPL-2 and was not copied.** `VICTORY_HALF_VIEWS` not added: NVIDIA already records half views; AMD has no NVIDIA float-view path. Launcher / Discord / MAX_FPS / mouse-clip not ported. VIctory-NVIDIA `12b1d16` GameInput mouse landed both `victory-hle` trees (`docs/_victory_nvidia_mouse_port.md`); `WINDOWS_BAR_MB` already in Best; play-nvidia BAR auto not copied
- realblastex/flamingo `89e131c` — mesh stride X×Y×Z (`a6163f2`) and LDS atomics as reads (`89e5d6c` / 7900XTX #204) both shader trees; `VICTORY_OSD` GDI overlay both GPU trees, default off, Play `-Osd` (`docs/_flamingo_skinning_osd_port.md`). GPL-3. Discord Rich Presence not copied. Runs 237–238 (every title buffer copy on the card) not copied: black scene. Dump hooks not copied
- uiliannn/VItoriaBr — remaining wave32 mesh/LDS (entangled); shadow-state / TDR caps
- Marvisak/VIctory — shader/watch backlog: `kill_exit` (#2306) both trees; `guard_aliases` NVIDIA (+ AMD `cover`); pre-guard/armed-page byte save blocked on journal model; `dead_on_edge`/`konst` blocked; `memory_mark` skip (`docs/_marvisak_shader_watch_backlog.md` · `_marvisak_kill_exit_port.md` · `_marvisak_watch_chain_port.md`); POPS/f16/root-constant already landed where noted
- xcl-dev/xcl — reference only (GPL-2.0-only; **no code copied**)
- ZigZagBoi1/ScarlettPort + rpatty-dev/PercyScarlett + PastiiJay/klbf-lab — tails matrix: `docs/_scarlett_klbf_percy_tails.md` (stretch/overlay/PS_HALVES/GATE_S/PAGE_LIST in; watchdog/FSPX/packs/water/FG/MAX_DIM out; resumable prebuild skip)
- zm0kiemedia/Neptune_VI — sanitize + **STALE_KEEP** + **TEXTURE_BACK_MODES** landed both; **`CLAMP_BATCH`** NVIDIA only (`docs/_neptune_indirect_sanitize_port.md`, `_neptune_stale_texback_port.md`, `_neptune_clamp_batch_port.md`)
- CwWwWwW/victory-fork — correctness **#1320** / **#1336** / **#1324** landed both @ `52ac4ec` (`docs/_victory_fork_correctness_port.md`)
- codec-d/cool_fox (local `cool_fox` @ `776b73e`) — blendshape init + sparse `TextureReady` + shared `table_extents` landed both (`docs/_cool_fox_init_sparse_port.md`); GPL-3; PORT/GUARD_HOT/ambient/VIEW_ADDRESSES not copied
- LooperSalty/AnyXboxX — reference launcher only (vendors combined victory)

## New donors registered 2026-11-26 (gta6-preload / Scarlett lineage)

| Local | Upstream | HEAD | Port policy |
|---|---|---|---|
| `PercyScarlett` | rpatty-dev/PercyScarlett | `e44c465` | Stretch/overlay from `runtime/victory`; shell GPL-2 rewrite-only |
| `ScarlettPort` | ZigZagBoi1/ScarlettPort | `424fc91` | Optional FSPX/wiring; xcl GPL-2 reference; stretch via Percy |
| `klbf-lab` | PastiiJay/klbf-lab | `0c529ca` + beta `6cce57e` | Surgical GPL-3 |

## Landed from VItoriaBr

See `docs/_vitoriabr_port.md` — credit uiliannn commits `c0b60a0`, `b62bbc0`, `77ad907`, `18df163`, Lilith133T `5603b45`.

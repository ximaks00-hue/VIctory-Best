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
- fablinoo/kelvaroq — 0038–0048/0061 in Best; UMA/remap 0062–0063 + public unified-memory layer deferred (thesis/README); 0064 NVIDIA only, not AMD-mirrored (`docs/_kelvaroq_memory_layer.md`)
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

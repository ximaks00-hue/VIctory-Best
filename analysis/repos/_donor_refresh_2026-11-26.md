# Donor refresh — 2026-11-26 evening

All local clones under `d:\GTA 6 inD3X\` fetched; ff-only pull where possible. Belobug `rx9070xt` had diverged (local +1 / remote +169) → hard-reset to `origin/rx9070xt` (`cd8dfc0`); local tip saved as `backup/local-rx9070xt-81ebb7b`.

## HEAD table (after refresh)

| # | Folder | Branch | HEAD | vs prior pin | Delta |
|---|---|---|---|---|---|
| 1 | VIctory-7900XTX | main | `2de9980` | moved (was `c9c932c` local / `9576c45` SOURCES) | README only (Series X 4K+RT goal) |
| 2 | VIctory-Belobug-AMD | rx9070xt | `cd8dfc0` | **+169** from `81ebb7b` | FSR4K, texture prelude, PORT 5–7, res/FPS |
| 3 | VIctory (DexNom) | main | `64bd58f` | unchanged | — |
| 4 | kelvaroq | main | `e062a82` | moved | README only (DXR / memory) |
| 5 | victory-fork | main | `52ac4ec` | **code** from `58de9bf` | descriptor/alias/split/shader/cache |
| 6 | VItoriaBr | main | `1361e19` | unchanged | — |
| 7 | Marvisak-VIctory | main | `63bcca4` | unchanged | — |
| 8 | xcl | main | `8b957bec` | moved | **GPL-2** — shaders prep / GameInput; reference only |
| 9 | cool_fox | main | `776b73e` | **large** from `caec503` | PORT/guard/sparse/init/snapshots |
| 10 | mandyhub | master | `1600cc2` | unchanged | — |
| 11 | PercyScarlett | main | `e44c465` | unchanged | — |
| 12 | ScarlettPort | main | `9cb484b` | rebrand | Scarlett* rename; xcl still GPL-2 |
| 13 | klbf-lab | main | `0c529ca` | unchanged | beta=`6cce57e` |
| 14 | victory-amd | vi-fx3 | `aa8399e` | unchanged | line already landed |
| 15 | Neptune_VI | main | `b900c64` | unchanged | line already landed |
| 16 | AnyXboxX | main | `37d4686` | unchanged | meta |

## Already absorbed (no action)

victory-amd / Neptune / Percy overlay / klbf halves / ASYNC pin / SYNC_SKIP / CLAMP_BATCH / PAGE_LIST / HEAP_FAST / watch s2 / PS_QUAD — prior wave.

Belobug/cool_fox PORT_1/5/7, frame_rate, resolution, VIEW_ADDRESSES — largely **already in Best AMD**.

## Ranked NEW ports (needed)

### Wave A — correctness (take now)

| Rank | Item | Source | Engines | Why | Status |
|---:|---|---|---|---|---|
| 1 | `submit_split` → `tables_done` (#1320) | victory-fork | both | Dynamic slot leak when `CUT_WAITS=0` | **landed** both — `_victory_fork_correctness_port.md` |
| 2 | Alias source `Held` (#1336) | victory-fork | both | UAF on placed alias texture | **landed** both — same |
| 3 | Dynamic heap `NEXT_ID` (#1324) | victory-fork | both | Release slots only to owning heap | **landed** both — same |
| 4 | Blendshape `required_initialization` | cool_fox | both | Heads/faces miss first CS under budget | **landed** `_cool_fox_init_sparse_port.md` |
| 5 | Sparse mip + `TextureReady` | cool_fox | both | Residency / LEVELS_ON_DEMAND correctness | **landed** |
| 6 | Shared descriptor `table_extents` | cool_fox | both | Slot pressure on multi-stage | **landed** |

### Wave B — NVIDIA catch-up (from fork / AMD)

| Rank | Item | Source | Notes | Status |
|---:|---|---|---|---|
| 7 | Mesh corner `0x1FF` | victory-fork | AMD already | **landed** NVIDIA (`0x3FF`→`0x1FF`); AMD skipped — `_nvidia_translator_catchup_port.md` |
| 8 | Cube LOD / `_cl` | victory-fork | AMD already | **landed** NVIDIA (log2 + `_cl` max); AMD skipped; GPU cube test not copied |
| 9 | Staging cache kill-safe (#1321) | victory-fork | AMD already different fix | **landed** NVIDIA as AMD retry (`0aa61ef`), not fork truncate |
| 10 | Pipeline panic finish (#1353) | victory-fork | both | **landed** NVIDIA only. AMD still has no Rust `catch_unwind` before `notify_all` (native compiler-crash guard is a different path) — not mirrored |
| 11 | Card `no_room` retry (#3198) | victory-fork | both | **landed** both — `Hosted.no_room` + `E_OUTOFMEMORY` → `ForNow` after 1000 ms — `docs/_card_no_room_retry_port.md` |
| 12 | Sampler Phi dual | victory-fork / cool_fox | NVIDIA (AMD already) | **landed** NVIDIA `sampler_phi_choice` + `call_sample` — `_sampler_phi_dual_port.md`. AMD not edited |

### Wave C — later / opt-in / skip

| Item | Why |
|---|---|
| PORT Claims / GUARD_HOT complete | **AMD Ready** (opt-in `VICTORY_PORT_GUARD=1`, hot off). NVIDIA deferred — `docs/_port_guard_claims_port.md` |
| Ambient unset→Estimate | Conflicts Safe Off |
| SLOT_VIEW_ADDRESSES | Dual-fork by design |
| DIRTY_4K / GATHER_SEGMENTS / WAVE_WHY | Measured no world gain |
| Belobug `-Fsr4K` | **Aliased** 2026-11-26 (`-Fsr` quality, `-Fsr4K` quality\|balanced\|performance). Image identical to DexNom `prepare_fsr_4k`. Prelude `5d6bd84` deferred — `docs/_belobug_cd8dfc0_triage.md` |
| xcl / Scarlett xcl / Percy shell | **GPL-2 — no copy** |
| XOR water (klbf beta) | Still open from prior triage; unchanged HEAD |

## Suggested order

1. ~~victory-fork #1320 + #1336 + #1324 (both)~~ **done** 2026-11-26
2. ~~cool_fox blendshape init + sparse TextureReady + table_extents (both)~~ **done** 2026-11-26 — `docs/_cool_fox_init_sparse_port.md` (skipped PORT/GUARD_HOT/ambient/VIEW_ADDRESSES)
3. ~~NVIDIA translator catch-up (#7–#10)~~ **done** 2026-11-26 (`docs/_nvidia_translator_catchup_port.md`). ~~#11 `no_room`~~ **done** both (`docs/_card_no_room_retry_port.md`). ~~#12 sampler phi~~ **done** NVIDIA (`docs/_sampler_phi_dual_port.md`)
4. ~~PORT Claims~~ **AMD Ready** 2026-11-26 (`docs/_port_guard_claims_port.md`); NVIDIA deferred. Belobug `-Fsr4K` **aliased** (`docs/_belobug_cd8dfc0_triage.md`). XOR still waits on playtest

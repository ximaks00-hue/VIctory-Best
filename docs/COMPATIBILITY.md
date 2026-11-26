# Compatibility map (no-game workstream)

## Engines

| | `engine/` NVIDIA | `engine-amd/` AMD |
|---|---|---|
| HEAD | `c06bd66` | `8ff3381` |
| Binary | `C:\vt-eng\diag\victory.exe` | `C:\vt-amd\diag\victory.exe` |
| Base lineage | victory-fork + VItoriaBr + kelvaroq + cool_fox | VIctory-7900XTX + Belobug + cool_fox AMD-safe |

## Feature presence

Legend: ● present (default-on) · ◐ opt-in env · ○ absent · — N/A

| Feature | eng | amd | Notes |
|---|:---:|:---:|---|
| HEAP_WORKER | ● | ● | |
| LOOKUP_CACHE / QUICK_FIND | ● / ○ | ○ / ◐ | |
| ASYNC_SUBMIT | ● | ● | 0040; Safe=`0` |
| QUEUE2 copy-engine default 3 | ● | — | `ec455c9`; Safe → `=0` |
| settle_for_fence on full dynamic heap | ● | ● | NVIDIA `077087a`; AMD `c61288c`. Bake 4-pass settle both (`d53c03c` / `349b897`) |
| ASYNC_PRESENT | ● | — | 0048 NVIDIA |
| WATCH_RESERVATION | ● | ● | 0045 |
| Null-event fence | ● | ● | 0046 |
| MESH_LAUNCH | ◐ | ◐ | both opt-in `VICTORY_MESH_LAUNCH=1` |
| DIRECT_CONSTANTS | ◐ | ◐ | both opt-in; AMD PORT-gated; fill_ahead NVIDIA only |
| plaincopy / COPY_PLAIN | ◐ | ◐ | AMD `efe786e`; off unless `=1` |
| cached_compute / WAVE_ZERO_MASK | ● | ● | 0047 |
| AMBIENT | ◐ | ◐ | |
| SHOW_AFTER | ◐ | ◐ | NVIDIA `1051790`; both presets `=1` |
| HOIST / STRETCH / COMPILER_GUARD | ○ | ● | Belobug |
| PORT_* | ○ | ◐ | `-Port` |
| GROUP_SYNC auto | ● | ● | both; wave64 AMD still waits every barrier |
| SLOT_VIEWS (t252) | ● | ○ | NVIDIA t252 root SRV. AMD uses in-stride **VIEW_ADDRESSES** — do not blind-port t252 |
| cool_fox Wave32 `Tracer::live` | ● | ● | NVIDIA prior; AMD `f92f5cd` |
| cool_fox `release_tables` | ● | ● | NVIDIA prior; AMD `e0879e0` |
| cool_fox RT gates | ● | ● | `55eb1b2` / `4bf9be4` |
| cool_fox INDIRECT_REST default-off | ○ | ● | `409775f` |
| RESIDENCY | ◐ | ◐ | NVIDIA `07b5c8b`; `-Residency` |
| d16 SLOT_TABLE_STRIDES (t251) | ● | ◐ | NVIDIA `17017cd`; AMD `3d8f3fe` via `VICTORY_TABLE_STRIDES=1` (`-Residency`) |
| LEVELS_ON_DEMAND | ◐ | ◐ | |
| BAKE_UPLOAD | ◐ | ◐ | NVIDIA `a9a056c`; AMD `a856d96`; `-Bake` / `-Residency` both |
| rebar_copy 0039 | ◐ | ◐ | NVIDIA `71b652d`; AMD `ee8e49f`; `-Residency` → 2048 both |
| depth_bounds (Marvisak) | ● | ● | hardware-gated; tests + draw replay |
| f16 inline `v_add_f16` (Marvisak) | ● | ● | `de415f5` / `0e015e1`; codes 240..=248 |
| Marvisak GPU trio (bytecode/CBV/UAV) | ● | ● | `ac2ba2b` / `200db41` |
| Marvisak root-constant dword0 offset | ● | ● | `b05f845` / `666b957` (#2154) |
| Frame-log counter deltas (kelvaroq 0064) | ◐ | ○ | NVIDIA `1d2af0e`; `VICTORY_STATS_SHM` / `diagnostics` feature; AMD sites differ — defer mirror |
| FSR HLE + 4K image patch (DexNom) | ○ | ◐ | HLE `3a56fe3` + image `3401c43`; `-Fsr` + `VICTORY_FSR_4K` + DLL dir |
| writeback / UMA 0062 | ◐ tests | ○ | NVIDIA `1185d42` `writeback_math` tests only; production unwired; UMA deferred |
| kelvaroq 0061 NO_DRAWS | ◐ | ◐ | `77d8bd6` / `38a14b1`; `VICTORY_NO_DRAWS=1` default off |
| Marvisak POPS collision seed | — | ● | AMD `5983166` (#2395); NVIDIA N/A |
| AMD indirect budget tests | — | ● | `b10d721` test harness aligned |
| xcl UMA | ○ | ○ | GPL-2 |

## Product entry (`Play.ps1`)

| Flag | Effect |
|---|---|
| `-GameDir` | Required. Canonical dump folder (exe + payload) |
| `-Exe` / `-LinkExe` | Optional external exe; LinkExe hardlinks/copies into GameDir |
| _(defaults)_ | Safe + Residency + Series X + vendor auto |
| `-Unsafe` | Aggressive mid-risk |
| `-SeriesS` | `--console series-s` |
| `-NoResidency` | Drop residency preset |

## Backend presets (`play-best.ps1`)

| Flag | Effect |
|---|---|
| `-Safe` (default when alone) | `ASYNC_SUBMIT=0`, `WATCH_RESERVATION=0`, `QUEUE2=0`, `FILL_WAIT=1` (NVIDIA); AMD also clears thin/hoist/stretch. On unless `-Unsafe` |
| `-Unsafe` | Restores aggressive mid-risk (ASYNC_SUBMIT on) until pin rewrite |
| `-Port` | AMD `PORT_*` (opt-in; Claims/GUARD_HOT incomplete) |
| `-Residency` | both: `RESIDENCY`, `BAKE_UPLOAD`, `REBAR` 2048, `LEVELS_ON_DEMAND`, `AMBIENT_AIR`; AMD also `TABLE_STRIDES`. Cache remains product `cache-best` (`VICTORY_CACHE_DIR`). Critical commit halves/off REBAR + 8 MiB prefetch |
| `-Bake` | `VICTORY_BAKE_UPLOAD=1` (also set by `-Residency`) |
| `-Fsr` | AMD FSR preset; needs `VICTORY_FIDELITYFX_DIR` (`3a56fe3`); sets `VICTORY_FSR_4K` for image patch (`3401c43`) |
| `-RayTracing` | `BVH_BUILDER=1` (also opens RT gates). **Off by default** — device-removal dumps needed when chasing RAYS loss |

## Merge policy

Surgical ports + unit tests; dual engines; credit donors; no xcl GPL-2; no blind `git apply`.

**HEADs:** `docs/PROGRESS.md`. **Gap list:** `docs/_gap_audit.md` (historical ranks). **Executive:** `docs/_full_audit.md`. **Open detail:** `docs/_remaining_fixes.md`.

**Open / deferred:** ASYNC_SUBMIT pin rewrite · dump-needed removal/RAYS · writeback relay/AMD Mapping · Claims/GUARD_HOT · UMA 0062/0063 · dead_on_edge · sky raise sample. Dual-engine signature/VIEW_ADDRESSES fork is **by design**.
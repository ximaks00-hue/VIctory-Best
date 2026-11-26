# Cross-donor gap audit (VIctory-Best)

**Date:** 2026-11-26 (historical ranks; live HEADs → `docs/PROGRESS.md`)  
**Best HEADs (at this audit snapshot):** `engine/` `b05f845`, `engine-amd/` `b10d721` — **superseded**; see PROGRESS / `_full_audit.md`  
**Previous snapshot:** `engine/` `d53c03c`, `engine-amd/` `349b897` (bake 4-pass settle + Marvisak GPU trio; Wave32 / FSR image / 0064 / writeback tests / root-constant / indirect tests still open)  
**Update:** Historical ranks **1–11** + items through root-constant / indirect-test align are **landed** (see commit list in body). Later waves also landed: fence/RTV, fill_ahead, host!/record_key, gated writeback (`VICTORY_WRITEBACK=1` default off), ambient sky capture, AMD Notes 64. **memory_mark**, **0055**, **0058**, **dead_on_edge** stay **skipped/blocked**. Writeback **relay/stall** + AMD range Mapping + Claims/GUARD_HOT **defer**. **UMA 0062/0063** **defer**.  
**Method:** symbol grep across donor trees under `d:\GTA 6 inD3X\` vs both Best engines; no `git apply`; excludes §Landed and §Skipped. Donor SHAs match `analysis/SOURCES.md` (same day).

## Landed (historical ranks 1–11 and named slices)

| Rank / name | Donor | Best state |
| --- | --- | --- |
| **1** residency | cool_fox `f4b48ad` | **Landed** NVIDIA `07b5c8b` — `VICTORY_RESIDENCY=1`. AMD already had a gated `residency.rs`. |
| **2** direct constants | kelvaroq `0038` | **Landed** AMD `cf8d584` (fill_ahead half skipped). NVIDIA opt-in already present. |
| **3** mesh launch | kelvaroq `0041` | **Landed** AMD `ef8193a`. NVIDIA opt-in already present. |
| **4** d16 table strides | cool_fox | **Landed** NVIDIA `17017cd` — `SLOT_TABLE_STRIDES` is **t251** (t252 is `SLOT_VIEWS`). **Landed** AMD `3d8f3fe` — same t251 path, gated on `VICTORY_TABLE_STRIDES=1` (`-Residency` on AMD). |
| **5** rebar copies | kelvaroq `0039` | **Landed** NVIDIA `71b652d`. **Landed** AMD `ee8e49f`. |
| **6** GROUP_SYNC auto | VItoriaBr `1361e19` | **Landed** AMD `f46c7cf`. NVIDIA already default-auto. |
| **7** BAKE_UPLOAD | cool_fox | **Landed** NVIDIA `a9a056c` and AMD `a856d96`. |
| **8** SHOW_AFTER | 7900XTX / cool_fox | **Landed** NVIDIA `1051790`. AMD already had `shows_other` / `VICTORY_SHOW_AFTER`. |
| **9** plaincopy | kelvaroq `0044` | **Landed** AMD `efe786e`. NVIDIA already opt-in. |
| **10** queue2 default 3 | kelvaroq `0040` | **Landed** NVIDIA `ec455c9`. AMD has no `queue2.rs`. |
| **11** FSR HLE | DexNom/VIctory `64bd58f` | **Landed** AMD `3a56fe3` — `victory-hle` `fidelityfx` + `VICTORY_FIDELITYFX_DIR` / `-Fsr`. No SDK DLLs in tree. |
| depth_bounds | Marvisak `842b0cb` | **Landed** both — NVIDIA `479be60`, AMD `d883950`. Hardware-gated. |
| queue2 settle (dynamic heap) | cool_fox | **Landed** both — NVIDIA `077087a`, AMD `c61288c`. |
| f16 inline constants | Marvisak `f3578e3` (#2493) | **Landed** both — NVIDIA `de415f5`, AMD `0e015e1`. |
| Marvisak GPU trio | `6fcbbe9`, `78ed12e`, `ea488a9` | **Landed** both — NVIDIA tip `ac2ba2b`; AMD tip `200db41`. |
| bake 4-pass settle | cool_fox `f4b48ad` | **Landed** both — `HostHeap::needs_gpu_settle_for_bake` loop (up to 4) + empty-list publish fence. NVIDIA `d53c03c`, AMD `349b897`. |
| Wave32 `Tracer::live` | cool_fox `f4b48ad` | **Landed** NVIDIA (prior `engine/`). **Landed** AMD `f92f5cd` — join-guard push in `resource.rs` (`_amd_wave32_port.md`). |
| FSR 4K title-image | DexNom `64bd58f` | **Landed** AMD `3401c43` — `native_1440p::prepare_fsr_4k` + `run.rs` / `fsr_preset.rs` behind `VICTORY_FSR_4K` (`_dexnom_fsr_image_port.md`). Native 1440p output path still skipped (no `native_frontend_viewport`). |
| kelvaroq 0064 counter deltas | kelvaroq `0064-monitor` | **Landed** NVIDIA `1d2af0e` — `monitor::log_count` on frame-line sites only; play path unchanged (`_kelvaroq_0064_port.md`). **Not mirrored** on AMD (bucketed `taken()` / no `framelog`). |
| writeback interval tests | DexNom `64bd58f` | **Landed** NVIDIA `1185d42` — `#[cfg(test)]` `writeback_math` only; no `mod writeback` in production (`_dexnom_writeback_plan.md`). |
| Marvisak root-constant dword0 | Marvisak `#2154` | **Landed** both — NVIDIA `b05f845`, AMD `666b957`; donor tests `root_constant_zero_offsets_*` (`_marvisak_next_port.md`). |
| AMD indirect budget tests | kelvaroq-style harness | **Landed** AMD `b10d721` — tests aligned with take-nothing / REST-default behavior (`_amd_indirect_fix.md`). |

## Skipped (already absorbed or out of scope)

| Source | Item | Why |
| --- | --- | --- |
| kelvaroq | 0038–0048 / 0041 / 0045–0047 core paths | Landed earlier (some opt-in defaults remain) |
| VIctory-Belobug-AMD | `HOIST_CLAMPS` / `STRETCH` / `COMPILER_GUARD` | `engine-amd` default-on |
| cool_fox | Wave32 guard (NVIDIA), `release_tables` (NVIDIA), `VICTORY_INDIRECT_REST` flip | `6726fb8` / `409775f` on `engine/` |
| mandyhub | Launcher UX | `Best-Launcher*.ps1` |
| victory-fork `f6a09d3` | Baseline tree | Absorbed into `engine/` |
| xcl `b49be183` | `gpu/uma.rs` | **GPL-2.0-only — do not copy** |
| Marvisak `219878a` | null shader view in `alias_source` | Best `alias_of` already returns `None` when `this.is_null()` |
| Marvisak `e815cef` (#2484) | `memory_mark_index` straddling writes | Best flat 64 KiB directory — not donor two-level bitmap (`_marvisak_memory_mark_port.md`) |
| kelvaroq `0055-descriptors` | `incremental_mirror` + unread-page retry | Needs kelvaroq batch sync (`_kelvaroq_0055_port.md`) |
| kelvaroq `0058-insn-clean` | CLZERO counted loops | Best batches CLZERO already (`_kelvaroq_0058_port.md`) |
| VIctory-7900XTX | `PORT_*` on NVIDIA | Intentionally AMD-only |
| DexNom/VIctory `64bd58f` | `writeback.rs` **production** wiring | Interval math tested at `1185d42`; no guest `watch` integration yet |
| DexNom `64bd58f` | `native_1440p::prepare` (non-FSR output) | Needs `VICTORY_NATIVE_1440P` + `draw.rs` hook absent on AMD |

---

## Ranked portable wins (not in Best HEAD)

Higher rank = better value ÷ conflict, still **portable**. Everything in §Landed above is **closed** and must not appear here.

| Rank | Donor | Symbol / file | Target | Conflict | No-game validation |
| ---: | --- | --- | --- | --- | --- |
| **1** | Marvisak `366a978` (#2468) | `dead_on_edge` | **both** | **Skipped** — Best uses `Lower::dead`/`stale`/`read_phis`, not donor `dead_on_edge` (`_marvisak_dead_on_edge_port.md`) | — |
| **2** | Marvisak `7ac1f54` (#2395) | POPS ordered-section collision id seeded `wave_id != collision_id` | **amd** (NVIDIA N/A) | **Low** — `emit/lower.rs` + `synthetic_tests.rs` | `cargo test -p victory-shader --lib` synthetic POPS cases |
| **3** | cool_fox `f4b48ad` | `Detached::release_tables` on completion | **engine-amd** | **Medium** — `list.rs` / `host.rs` hotspot | NVIDIA already landed; mirror hooks only |
| **4** | kelvaroq `0061-no-draw` | `VICTORY_NO_DRAWS=1` — black frame, CPU ceiling diagnostic | **both** | **Low** | off by default; smoke `cargo test -p victory-gpu` |
| **5** | Marvisak `136e39d` / `106377d` / `384b0c0` | armed-page alias + partial refresh + pre-guard byte save | **both** | **Medium** — `watch.rs` | donor GPU tests when present |
| **6** | Marvisak `120233c` / `4a53da7` | `konst` ignores guarded `v_mov_b32`; `kill_exit` loop discard | **both** | **Low–medium** | per-commit donor tests |
| **7** | Marvisak watch | `guard_aliases` — merge overlapping guard pairs | **both** | **Medium** — `watch.rs` | donor tests |
| **8** | kelvaroq `0062-remap` + `0063-uma` | `VICTORY_LAZY_REMAP` / `VICTORY_UMA` / `PoolRead` | **defer** | **Very high** | CPU-only tests in patches; do not port until shader queue clears |

### Marvisak / watch backlog (still absent as named symbols)

| Commit | What Best still does |
| --- | --- |
| `366a978` (#2468) | No `dead_on_edge`; stale SGPRs on dead edges not cleared on guarded scalar writes. |
| `7ac1f54` (#2395) | POPS collision id in ordered sections not seeded to avoid `wave_id + ~collision_id == 0` footgun. |
| `120233c` (#2448) | `Lower::konst` does not ignore guarded/modified `v_mov_b32`. |
| `4a53da7` (#2306) | No `kill_exit` — loops that exit to a no-output end are not treated as non-discard. |
| `136e39d` (#2455) | Alias that cannot be guarded: NVIDIA `guard_aliases` keeps the block not clean; AMD `cover` already did. Saved-byte half blocked (`_marvisak_watch_chain_port.md`). |
| `106377d` (#2377) | **Blocked** — no `Tracked::saved` / `refreshed`. Submission snapshot is `Shadow::before`; `merge_under_writes` already updates it. |
| `384b0c0` (#2239) | **Partial** — dirty/`PUBLISHED` bits clear before `VirtualProtect` (NVIDIA `release`, AMD `unguard`). No per-fault byte save. |
| watch | `guard_aliases` is in NVIDIA `watch.rs`. AMD uses `cover` (same “stay changed” result). |

### Deferred / research (not next)

| Item | Why it waits |
| --- | --- |
| kelvaroq `0062-remap` + `0063-uma` | Rank 8 — memory-model rewrite, overlaps AMD `port.rs`. |
| xcl `uma.rs` | GPL-2.0-only. |
| kelvaroq `0064-monitor` **AMD mirror** | NVIDIA `1d2af0e` landed; AMD `copystat`/`shadow`/`dropped` sites differ (`_kelvaroq_0064_port.md` § AMD). |
| kelvaroq `0051-indirect` `end_batch` | Symbol absent; mesh launch landed; re-read before touching `indirect.rs`. |
| Belobug `origin/main` only | `VICTORY_AMBIENT_SKY` / FPS overlay — not on `rx9070xt` HEAD. |
| Marvisak post-root queue | `bac1364`, `e62dce4`, `5312628`, … — heap/view lifecycle; one commit each with donor tests. |
| kelvaroq default-on `VICTORY_DIRECT_CONSTANTS` / `VICTORY_COPY_PLAIN` | Code in; defaults stay opt-in until game A/B. |
| cool_fox `cache-pareto` / `Play-VIctory.cmd` | Script preset only. |
| DexNom writeback **production** | After shader queue; tests at `1185d42` only. |

---

## Donor coverage matrix

| Donor | HEAD | Still contributes | Mostly absorbed |
| --- | --- | --- | --- |
| cool_fox | `f4b48ad` | AMD `release_tables` only | residency, d16 both, bake both, SHOW_AFTER, queue2 retries, Wave32 both, NVIDIA `release_tables` |
| kelvaroq | `0a3c30d` | **0061** no-draw; **0062/0063 defer**; 0064 AMD mirror (research) | 0038–0048, plaincopy, queue2, mesh, rebar both; 0064 NVIDIA; 0055/0058 skipped |
| VItoriaBr | `1361e19` | — | GROUP_SYNC, SLOT_VIEWS, barrier auto |
| VIctory-7900XTX | `9576c45` | — | PORT, THIN, HEAP, SHOW_AFTER pattern |
| VIctory-Belobug-AMD | `81ebb7b` | `origin/main`-only ambient sky / FPS UI (research) | HOIST, STRETCH, COMPILER_GUARD, vram_keep, keep_shown |
| DexNom/VIctory | `64bd58f` | writeback **wire-up** (tests only today) | FSR HLE + **FSR 4K image** AMD |
| Marvisak-VIctory | `63bcca4` | shader phi/POPS/watch slices (§ backlog) | depth_bounds; f16; GPU trio; root-constant dword0 |
| victory-fork | `f6a09d3` | — | NVIDIA engine base |
| mandyhub | `1600cc2` | — | Launcher helpers |
| xcl | `b49be183` | — | GPL-2 skip |

---

## Suggested port sequence (no game)

```text
Both:    (1) Marvisak dead_on_edge → (2) 0061 no-draw → (3) watch/phi slices (one commit each)
AMD:     (4) Marvisak POPS collision → (5) cool_fox release_tables
Skip:    memory_mark, 0055, 0058, dead_on_edge half-port, native 1440p output hook
Defer:   writeback relay/stall, AMD range Mapping, Claims/GUARD_HOT, UMA 0062/0063
Defer:   kelvaroq 0062/0063 UMA; xcl UMA; 0064 AMD mirror; Belobug main-only ambient sky
```

### Top 5 next ports

1. **Marvisak #2468 `dead_on_edge`** — both `emit/lower.rs`.
2. **Marvisak #2395 POPS collision id** — `engine-amd` `lower.rs` + synthetic tests.
3. **cool_fox `Detached::release_tables`** — `engine-amd` `list.rs` / `host.rs` mirror (NVIDIA has it).
4. **kelvaroq `0061-no-draw`** — both; paired CPU-ceiling diagnostic.
5. **Marvisak watch chain** — `384b0c0` pre-guard bytes, then armed-page refresh (`136e39d` / `106377d`), then `guard_aliases`.

### Standard verification block

```powershell
.\scripts\build-best.ps1 -Vendor nvidia -Build diag
.\scripts\build-best.ps1 -Vendor amd -Build diag
# per engine tree:
cargo check -p victory-shader -p victory-gpu -p victory-hle --offline
cargo test -p victory-shader --lib --offline
cargo test -p victory-gpu --lib --offline
```

---

## Executive summary (gap list)

1. At **`b05f845` / `b10d721`**, ranks **1–11** and named slices through **Wave32 AMD**, **FSR image**, **0064 NVIDIA**, **writeback tests**, **root-constant**, **bake settle**, and **indirect test align** are **landed** — not open.
2. **Open portable queue** is narrow: **dead_on_edge**, **POPS AMD**, **release_tables AMD**, **0061-no-draw**, **Marvisak watch/phi backlog**, plus **UMA defer**.
3. **Skipped** unchanged: **memory_mark**, **0055/0058**, **DexNom writeback production**, **native 1440p output** without viewport hook.
4. **0064 AMD** and **Belobug main-only UI** stay **research/defer**, not ranked portable wins.
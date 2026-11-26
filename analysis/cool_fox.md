# codec-d / cool_fox — repository analysis vs VIctory-Best

**Source tree:** `d:\GTA 6 inD3X\cool_fox`  
**Mirror:** [DoubleGhosty/cool_fox](https://github.com/DoubleGhosty/cool_fox.git) (GPL-3.0-or-later)  
**Pinned HEAD:** `f4b48ad` — *Publish the pareto-residency Windows build and portable launcher* (2026-11-25, codec_d)  
**Upstream product:** [codec-d/cool_fox](https://github.com/codec-d/cool_fox) private releases (Windows x64 ZIP + `victory-3d-rtx-pareto-residency.exe`)

Compared against:

| Tree | Role in VIctory-Best |
|---|---|
| `VIctory-Best/engine-amd/` | AMD path (7900XTX `9576c45` + Belobug HOIST/HEAP/PORT) |
| `VIctory-Best/engine/` | NVIDIA path (victory-fork base) |
| `VIctory-7900XTX/` | Donor checkout (`9576c45`); partial cool_fox already merged at `a12870a` |

---

## 1) What is cool_fox relative to 7900XTX / victory-fork?

### Lineage

- README and crate layout match **avatarmanz/VIctory-7900XTX** (AMD-oriented fork of fxceless/victory-fork), but **codec-d/cool_fox** repointed the product at **NVIDIA RTX residency and memory pressure** (RTX 5090 / 32 GiB RAM sessions in `docs/bug-journal.md`).
- The **DoubleGhosty mirror is a single-commit snapshot** (`git log` shows only `f4b48ad`). Full commit history lives on codec-d upstream; cited SHAs in engine-amd comments include `641835a4`, `fabb872a`, `c64fc9b4`, `08e4574d`, `e94d277a`, `581b0cb9`.
- **VIctory-7900XTX** already absorbed an eval merge: `a12870a` *Merge eval/coolfox: the AMD-safe parts of codec-d/cool_fox* (two-plane compose, TablePlan, barrier fix; residency / fallback heaps / XMA refill **behind switches, off**).
- **VIctory-Best `engine-amd`** is **ahead** of the cool_fox mirror for AMD product work: extra crates (`heap_worker.rs`, `port.rs`, `frame_rate.rs`, `texstore.rs`, …) and ~53 additional `VICTORY_*` env hooks vs cool_fox source.

### Crate tree delta (same paths, different contents)

| Only in engine-amd / 7900XTX (not in cool_fox mirror) | Notes |
|---|---|
| `victory-gpu/src/heap_worker.rs` | Belobug/fork heap path in Best AMD preset |
| `victory-gpu/src/port.rs`, `port_descriptors.rs` | PORT constants — main 7900XTX FPS win |
| `victory-loader/src/frame_rate.rs`, `descriptor_sites.rs` | FPS unlock + PORT loader sites |
| `victory-gpu/src/lightprobe.rs`, `texstore.rs`, `texlate.rs` | Light/texture research |

cool_fox adds **no new crate files**; it **diverges inside** shared paths (GPU host/draw/descriptor, shader emit/resource, residency).

### Unique commits / features (relative to engine-amd pin)

Notable in cool_fox **only** or **behaviorally different**:

1. **Always-on host residency** — `residency.rs` has no `VICTORY_RESIDENCY` gate; admission logic always runs. engine-amd keeps the same module **off unless `VICTORY_RESIDENCY=1`** (ported earlier from cool_fox commits).
2. **Pareto launcher preset** — `Play-VIctory.cmd pareto-residency` (Series S, RTX-tested env block, `cache-pareto` shader cache).
3. **NVIDIA dynamic descriptor slot lifecycle** — `Detached::release_tables()` in `list.rs` / `host.rs` (262k pool exhaustion on NVIDIA).
4. **Wave32 shader guard fix** — `victory-shader/src/resource.rs` (`a_guarded_access_excludes_dead_lane_edges_at_a_join`); transmission / eye shaders.
5. **d16 typed table strides** — `SLOT_TABLE_STRIDES`, `heap_strides`, `VIEW_INTEGER` paths in `emit/shader.rs`, `emit/lower.rs`, `descriptor/host.rs`, `draw.rs` (facial deformation / wrapped meshes); **absent** from engine-amd grep (`SLOT_TABLE_STRIDES` not present).
6. **Synchronous bake upload path** — `BAKE_UPLOAD`, `execute_sync_internal`, `flush_for_bake` in `draw.rs` / `host.rs` (not in engine-amd).
7. **`VICTORY_INDIRECT_REST` default inverted** — cool_fox: REST clamp **off** unless `=1`. engine-amd: REST **on** unless `=0` (pre-fix semantics that zeroed subsequent indirect draws).
8. **RT pipeline gating switches** — `VICTORY_ACTIVATE_RAYS`, `VICTORY_RT_RESOLVE` (`pipeline/make.rs` only in cool_fox).
9. **`docs/bug-journal.md`** — RTX 5090 measurement and fix log (not in 7900XTX donor).

### vs victory-fork (`engine/`)

- **No** `residency.rs`, **no** `release_tables`, **no** bake-upload path, **no** d16 table-stride shader port.
- NVIDIA Best already sets `HEAP_WORKER`, `LOOKUP_CACHE`, kelvaroq ports in `play-best.ps1`; cool_fox instead optimizes **memory commit / texture staging / descriptor tables** under RAM pressure.

---

## 2) What is **pareto-residency**?

**Name:** Product label for codec-d’s **RTX-oriented residency build**, not a separate Rust module or `VICTORY_PARETO_*` switch.

### Files

| Path | Role |
|---|---|
| `cool_fox/Play-VIctory.cmd` | Only accepted arg: `pareto-residency`; sets env and runs `victory-3d-rtx-pareto-residency.exe` or `target\release\victory.exe` |
| `cool_fox/docs/bug-journal.md` | Engineering log: memory, staging, OOM, RTX 5090 A/B, shader fixes |
| `cool_fox/README.md` | Points to codec-d GitHub **private releases** ZIP |
| Release binary | `victory-3d-rtx-pareto-residency.exe` (artifact; may be absent in source-only mirror) |
| External receipts | Referenced as `../XCL-frame-timing/pareto-residency-comparison` (outside repo) |

### Environment variables set by `Play-VIctory.cmd` (pareto preset)

| Variable | Value | Also in `play-best.ps1` AMD preset? |
|---|---|---|
| `VICTORY_GAME_DIR` | `..\GTA6.Xbox.v1.0.2.1` if unset | User-provided |
| `VICTORY_CACHE_DIR` | `%LOCALAPPDATA%\VIctory\cache-pareto` | No (uses default cache) |
| `VICTORY_AMBIENT_AIR` | `1.5` if unset | No (switch exists in engine-amd, not preset) |
| `VICTORY_TEXTURE_NO_WAIT` | `1` | Yes (AMD) |
| `VICTORY_RELAY` | `2` | Yes |
| `VICTORY_WIDE_BACK` | `1` | Yes |
| `VICTORY_CARD_REHASH_RUNS` | `1` | Yes |
| `VICTORY_JOIN_COPIES` | `1` | Yes |
| `VICTORY_INDIRECT_WINDOW` | `1` | Yes |
| `VICTORY_RELAY_COPY` | `1` | Yes |
| `VICTORY_CARD_STEPS` | `2` | Yes |
| `VICTORY_INDIRECT_BATCH` | `2` | Yes |
| `VICTORY_MAP_THREADS` | `1` | Yes |
| `VICTORY_CARD_AWAKE` | `1` | Yes |
| `VICTORY_SHOW_AFTER` | `1` | Yes |
| `VICTORY_AMBIENT` | `0.8` | Yes (AMD `0.8`) |
| `VICTORY_THIN` | `1` | Yes (AMD non-Safe) |
| `VICTORY_JOIN_PARTS` | `8` | Yes |
| `VICTORY_UPLOAD_AHEAD` | `1` | Yes |
| `VICTORY_LEVELS_ON_DEMAND` | `1` | **No** in `play-best.ps1` |
| `VICTORY_CARD_BUFFERS_MIN_KB` | `64` | NVIDIA only in Best |
| `VICTORY_LOG` | `warn` if unset | No |

**Implicit (code, not cmd):** residency budgets **always active** in cool_fox; engine-amd needs **`VICTORY_RESIDENCY=1`** for equivalent logic.

**Pareto does not set:** `VICTORY_HEAP_WORKER`, `VICTORY_PORT_*`, `VICTORY_BVH_BUILDER`, `VICTORY_RESIDENCY` (N/A in cool_fox).

### Measured claims (`docs/bug-journal.md`)

Hardware emphasized: **RTX 5090, 32 GiB RAM**, opening save, controlled-ish A/B vs prior `pareto-rtx-fast` build (`fabb872`).

| Claim | Caveat |
|---|---|
| Median frame time **64.2 → 54.8 ms** (15 heavy intervals, ≥1000 draws/frame) | Directional; runs progressed at different rates; window capture overlapped baseline |
| Later confirm: **54.3 ms** median over 120 intervals; **39** intervals ≤50 ms | Same opening save; descriptor-slot warnings persisted |
| Peak process commit **~27–34 GiB**; adapter use **~17–19 GiB** | 32 GiB host RAM stress case |
| **Zero** E_OUTOFMEMORY / Rust alloc abort after pool backoff + commit gates | After patches documented 15:56–16:07 |
| GPU tests cited: **331–335** passed (suites named in journal) | CI-style unit/device tests, not full game matrix |
| Visual: street + characters textured; transmission/eye shaders recovered after Wave32 fix | Validated on NVIDIA path |

No comparable fps table for **RX 7900 XTX** in cool_fox README (README still describes 7900XTX numbers from upstream fork text).

---

## 3) Unique `VICTORY_*` switches not in engine-amd

**Strictly new symbols in cool_fox source** (grep across `*.rs`):

| Switch | File | Purpose |
|---|---|---|
| `VICTORY_ACTIVATE_RAYS` | `victory-gpu/src/pipeline/make.rs` | Skip / gate RT pipeline activation (`=0` skips) |
| `VICTORY_RT_RESOLVE` | same | Skip RT resolve compile queue unless `=1` |

**Not new names, but semantically unique vs engine-amd:**

| Switch | cool_fox | engine-amd |
|---|---|---|
| `VICTORY_INDIRECT_REST` | **Off** unless `=1` | **On** unless `=0` |
| *(residency)* | always on | `VICTORY_RESIDENCY=1` required |

engine-amd has **~53 switches** in code that cool_fox lacks (PORT/HEAP/compile guard, `VICTORY_RESIDENCY`, `VICTORY_FRAME_INTERVAL_MS`, `VICTORY_PLANES`, …). See `docs/_cool_fox_switches.txt` vs engine-amd grep delta.

---

## 4) Launcher / scripts / docs worth copying into VIctory-Best

| Asset | Copy? | Notes |
|---|---|---|
| `Play-VIctory.cmd` pattern | **Adapt** | Add `-Residency` or NVIDIA profile segment to `scripts/play-best.ps1`: `LEVELS_ON_DEMAND=1`, `VICTORY_AMBIENT_AIR=1.5`, dedicated `VICTORY_CACHE_DIR` suffix `cache-pareto` for A/B |
| `docs/bug-journal.md` | **Yes (docs)** | Link from `docs/PROGRESS.md` as NVIDIA 32 GiB playbook; no engine edit |
| `scripts/play.ps1` | **Low** | Nearly same as 7900XTX; Best already has richer `play-best.ps1` |
| `README.md` release section | **Partial** | codec-d release URL + hardware requirements for users testing NVIDIA residency |
| `victory.example.toml` | **No** | Identical role to engine-amd copy |
| `docs/replay.md`, `findings.md` | **No** | Already duplicated under engine-amd |

**Do not copy** `victory-3d-rtx-pareto-residency.exe` into Best repo (binary artifact; build from ported sources).

---

## 5) Surgical port candidates (ranked: value vs conflict risk)

Assessment without running the game; based on file presence, merge history, and dual-engine layout.

| Rank | Target engine | Patch (from cool_fox) | Value | Conflict risk | Rationale |
|---|---|---|---|---|---|
| **1** | `engine/` | `victory-shader/src/resource.rs` guard/join fix + test | **High** — transmission/VFX black squares on Wave32 | **Medium** — touches hot shader tracer; cache invalidation | No equivalent in engine; VItoriaBr wave work nearby |
| **2** | `engine/` | `list.rs` `release_tables()` + `host.rs` completion hooks | **High** — NVIDIA 262k dynamic descriptor drops | **Medium** — `host.rs` is merge hotspot | Missing entirely in engine; bug-journal proven symptom |
| **3** | `engine/` + optionally `engine-amd` | d16 + `SLOT_TABLE_STRIDES` + `heap_strides` (shader + `descriptor/host.rs` + `draw.rs`) | **High** — face/mesh deformation | **High** — new translator root SRV; **shader cache bust** (`made>0`) | engine-amd has partial `VIEW_INTEGER` without table strides |
| **4** | `engine/` | `residency.rs` + deltas in `pool.rs`, `texture/ahead.rs`, `draw.rs` admission | **High** on **32 GiB NVIDIA** | **High** — always-on vs switch; large draw/host diff | engine has **no** residency module today |
| **5** | `engine/` | Bake path (`BAKE_UPLOAD`, `execute_sync_internal`, `flush_for_bake`, descriptor publish helpers) | **Medium** — ped/decoration streaming under commit pressure | **High** — new sync queue + draw.rs state | Absent in engine-amd |
| **6** | `engine-amd` | Flip `VICTORY_INDIRECT_REST` default to cool_fox semantics | **Medium** — fewer “all indirect draws empty” frames | **Low** — one function in `indirect.rs` | Aligns with bug-journal fix; may change AMD indirect timing |
| **7** | `engine-amd` | Merge latest cool_fox `residency.rs` **into** gated module (not always-on) | **Medium** on 32 GiB systems | **Medium** — engine-amd already forked residency with `VICTORY_RESIDENCY` | Prefer porting **threshold numbers** and tests, keep switch |
| **8** | `engine/` | `VICTORY_ACTIVATE_RAYS` / `VICTORY_RT_RESOLVE` | **Low** — compile-time / queue hygiene | **Low** | Diagnostics only |
| **9** | Scripts only | Pareto env block + `cache-pareto` | **Medium** — reproducible NVIDIA preset | **Low** | No Rust conflict |
| **10** | Skip | Full tree replace | — | **Extreme** | Would drop HEAP/PORT/Belobug/kelvaroq work in engine-amd |

**Recommended order for VIctory-Best:** (9) preset → (1)+(2) for NVIDIA stability → (6) for AMD quick win → (3) only with fresh shader cache plan → (4)+(5) as a dedicated “NVIDIA residency” branch with game A/B.

---

## 6) License confirmation

| Check | Result |
|---|---|
| Root `LICENSE` | GNU GPL v3 full text present |
| `Cargo.toml` / workspace | `license = "GPL-3.0-or-later"` |
| `README.md` | States GPL-3.0-or-later, same as VIctory |
| `docs/asset-policy.md` | Exception list for non-GPL assets (standard VIctory pattern) |
| XCL reference | Read-only (GPL-2.0-only), no XCL code shipped |

**Conclusion:** cool_fox is **GPL-3.0-or-later**. Ports into VIctory-Best must **preserve copyright notices**, **document upstream** (codec-d/cool_fox + commit SHA), and stay **GPL-3** compatible with existing engine trees.

---

## 7) Usefulness summary vs VIctory-Best dual engines

| Axis | cool_fox vs `engine-amd` | cool_fox vs `engine/` (NVIDIA) |
|---|---|---|
| AMD FPS (7900 + PORT) | **Donor is behind** Best AMD | N/A |
| NVIDIA 32 GiB residency | **Ahead** (always-on + bake + descriptors) | **Ahead** |
| Shader / DXIL | **Ahead** on d16 table + guard fix | **Ahead** |
| Launcher / UX | Single CMD + private ZIP | Best has `play-best.ps1`; add pareto preset |
| Diagnostics | Excellent bug journal | engine has timing runs; journal still useful |
| Stability claims | RTX 5090 session data only | Not a substitute for kelvaroq TDR work |

**Bottom line:** Treat cool_fox as a **NVIDIA memory/residency + shader correctness donor**, not a replacement for `engine-amd`. Most AMD-relevant cool_fox ideas are **already** in engine-amd behind `VICTORY_RESIDENCY` / compose / fallback heaps (`a12870a` lineage).

---

## Executive summary

**cool_fox** (codec-d, HEAD `f4b48ad`) is a **single-commit mirror** of an NVIDIA-focused VIctory tree built on 7900XTX/fork lineage. It packages the **pareto-residency** preset (`Play-VIctory.cmd` + `cache-pareto` + always-on memory admission) and documents **RTX 5090 / 32 GiB** wins (~10 ms median frame time directional, OOM fixes) in `docs/bug-journal.md`. **VIctory-Best `engine-amd` already contains earlier cool_fox residency/compose ports (switch-gated)** plus substantial AMD-only work (PORT, HEAP, HOIST) that cool_fox lacks. The highest-value **not-yet-in-Best** pieces are **`release_tables` / descriptor pool fixes**, **Wave32 `resource.rs` guard fix**, **d16 `SLOT_TABLE_STRIDES` mesh path**, **bake-upload sync path**, and **inverted `VICTORY_INDIRECT_REST` default**—target **`engine/` first**, with script-only pareto presets as a low-risk start. License: **GPL-3.0-or-later**, confirmed in `LICENSE` and workspace metadata.
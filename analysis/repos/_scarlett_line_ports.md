# Scarlett-line port priority (Best)

Reports landed: `09-PercyScarlett.md`, `10-ScarlettPort.md`, `11-klbf-lab.md`.

## Unified next ports

| Rank | Candidate | Source | Engines | Status |
|---:|---|---|---|---|
| **1** | Series S FSR4 → colour stretch | Percy `runtime/victory` | both | **landed** `_scarlett_stretch_port.md` |
| **2** | `PS_HALVES` + `NAN_GUARD` | klbf-lab `main` | **engine-amd** | **landed** `_klbf_ps_halves_port.md` |
| **3** | resumable prebuild + crashed skip | klbf-lab `main` | **engine-amd** | **skipped** — Best `warm` + COMPILER_GUARD |
| **4** | overlay plane blend | Percy `runtime/victory` | NVIDIA | **landed** `_scarlett_overlay_port.md` |
| **5** | `PIPELINE_GATE_S` | klbf-lab `main` | **engine-amd** | **landed** `_klbf_pipeline_gate_port.md` |
| later | water physics | klbf `origin/beta` `6cce57e` (vx-layer/XTP) | engine-amd |
| later | `VICTORY_FRAMEGEN` | klbf `origin/beta` `ffx.rs` | AMD opt-in |
| never | Percy shell / ScarlettPort `runtime/xcl` | GPL-2 | reference only |

---

## PercyScarlett (`e44c465`) — ranked for Best

See `09-PercyScarlett.md`. Stretch originates in ScarlettPort (`over.rs`); concrete files in this tree are Percy `runtime/victory` only. Root Percy shell = GPL-2 — no copy.

| Rank | Candidate | Percy paths | Engines | License | Risk |
|---:|---|---|---|---|---|
| 1 | FSR4 dispatch → colour stretch (Series S black world) | `runtime/victory/crates/victory-hle/src/modules/ffx.rs`; `…/victory-gpu/src/stretch.rs`; `list::upscale_stretch`; `apps/victory/src/run.rs` (`TakeDispatch`) | both (NVIDIA first) | GPL-3 runtime; credit ScarlettPort+Percy | medium |
| 2 | Overlay plane blend on present | `…/victory-gpu/src/host.rs` (`Blend`/`BLEND_HLSL`); `queue.rs` second plane | `engine` NVIDIA (AMD already has `present_planes`) | GPL-3 | **landed** |
| 3 | Title stall watchdog hold | `apps/victory/src/run.rs` → `hold_watchdog` (RVA poke; or map to `VICTORY_POKE`) | both | GPL-3 | high (RVA brittle) |
| 4 | `VICTORY_DESER_DUMP` console PSO blobs | `…/victory-gpu/src/device.rs` (slot `0x218`) | both (diag) | GPL-3 | low |
| 5 | Prologue / 8 GB Series S UX | `scripts/play-prologue.ps1`, `docs/PROLOGUE.md` | scripts rewrite only | GPL-2 shell — ideas only | low |

Ignore: GPL-2 root GUI/shims; `PercyPort/` black-world tree; blind full-tree apply; DStorage path logs (already in Best); ScarlettPort `OWN_UPSCALER` env without `over.rs` in local snapshot.

## klbf-lab — ranked for Best

| Rank | Donor path | Candidate | Engines | License | Status |
|---|---|---|---|---|---|
| **1** | klbf-lab `victory-shader/.../lower.rs` + `shader_cache.rs` | `VICTORY_PS_HALVES` + `VICTORY_NAN_GUARD` (wave32 halves + NaN/Inf on colour/typed stores) | **engine-amd** first | GPL-3 | report `11-klbf-lab.md` — port candidate |
| **2** | klbf-lab `apps/victory/src/prebuild.rs` + `pipeline/library.rs::crashed` | resumable prebuild + `prebuild-crashed.txt` skip (complements Belobug `COMPILER_GUARD`) | **engine-amd** | GPL-3 | report `11-klbf-lab.md` — port candidate |
| **3** | klbf-lab `pipeline/make.rs` | `VICTORY_PIPELINE_GATE_S` load-time pipeline wait budget | engine-amd → both | GPL-3 | report `11-klbf-lab.md` — port candidate |
| 4 | klbf-lab `dstorage.rs` | `VICTORY_PAGE_LIST=enqueue\|submit\|late` knob | both | GPL-3 | report `11-klbf-lab.md` — low-risk knob |
| 5 | klbf-lab `ffx/simple.rs`, `ffx/rgb9e5.rs` | no-SDK bilinear + rgb9e5 FSR output (diff vs DexNom `fidelityfx.rs`; do not duplicate upscale HLE) | engine-amd opt-in | GPL-3 | report `11-klbf-lab.md` — compare first |
| 6 | klbf-lab `docs/klbf/MEASUREMENT.md`, `tools/fps-session.py`, BM-v1 | shared FPS protocol / bench harness | scripts only | GPL-3 | report `11-klbf-lab.md` — adopt method |
| — | klbf-lab `origin/beta` `6cce57e` | water physics (vx-layer/XTP; ocean height readback + XOR swizzle) | engine-amd later | GPL-3 | **fetched** — map vs vx-layer/XTP before port |
| — | klbf-lab `origin/beta` `ffx.rs` | `VICTORY_FRAMEGEN=1` (FidelityFX FG DLL) | AMD opt-in only | GPL-3 | **code on beta** — Best DexNom still refuses FG by default; optional later |


## ScarlettPort (`424fc91`) — ranked for Best

See `10-ScarlettPort.md`. Stretch/ffx **missing** in this shallow HEAD; Percy already holds the living GPL-3 port of ScarlettPort `over.rs`. Do not confuse with Best AMD DexNom `-Fsr`.

| Rank | Donor | Candidate | Engines | License | Status |
|---|---|---|---|---|---|
| 1 | PercyScarlett `runtime/victory` (from ScarlettPort `over.rs`; absent in ScarlettPort@`424fc91`) | Series S FSR4→stretch: `ffx.rs` / `stretch.rs` / `list::upscale_stretch` / `run.rs` `TakeDispatch` | **both** (Series S path) | GPL-3 | ranked — port via Percy |
| 2 | ScarlettPort `victory-shader/.../native.rs` | FSPX/ACCC native parse (`fspx_program`) | both (after #1) | GPL-3 | ranked — optional |
| 3 | ScarlettPort `root.rs` / `d3d12x.rs` / `device.rs` | Upscaler root-deserializer + CreateCommittedResourceX wiring | both (diff-gate) | GPL-3 | ranked — verify gap |
| 4 | ScarlettPort `ambient.rs` + LOOK / `SHADER_FIXES` | Picture packs | both | GPL-3 | ranked — A/B |
| 5 | ScarlettPort upload / pipeline | `FAIR_DUE=2`, `TEX_SPAN_PCT`, `CARD_ROOM_KEPT_MB`, screen workers | both | GPL-3 | ranked |
| 6 | ScarlettPort `play-victory.ps1` / `docs/RUNTIMES.md` | Stable Series S env bundle | both (profiles) | GPL-3 ideas | ranked |
| — | ScarlettPort `runtime/xcl/` + `patches/xcl-stack.patch` | FSR4 probes / console FFX HLE | — | GPL-2-only | **ignore — reference only** |
| — | ScarlettPort `engine/` @`424fc91` | Expect in-tree `over.rs` / `hooks.rs` / `OWN_UPSCALER` reader | — | — | **ignore — missing in HEAD** |

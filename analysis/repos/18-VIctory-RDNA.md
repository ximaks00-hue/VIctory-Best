# VIctory-RDNA — donor report

Source: `d:\GTA 6 inD3X\VIctory-RDNA` · origin `https://github.com/XaviFortes/VIctory-RDNA.git`  
HEAD `2c5a395` · GPL-3.0-or-later · ~163 commits.

## Identity

AMD RDNA3-tuned VIctory (RX 7900 XT claimed). Lineage: Marvisak + avatarmanz/VIctory-7900XTX. Standard `crates/` layout + Python/Tk `launch.bat` + `scripts/rdna-preset.json`.

Claims (README, Series X 4K, self-reported): **~23.1 fps median** (peaks ~25–29); preparing ~29.5 ms; settle waits ~0 ms; ~842 MB in-place. Treat as donor marketing until Best A/B.

## Unique vs Best AMD (`engine-amd/`)

| Item | RDNA | Best AMD | Verdict |
|---|---|---|---|
| `VICTORY_PORT_BUFFERS=1` (>4 GiB contiguous-section place + relay hazard) | Yes (`port.rs`) | **Landed** AMD opt-in (`docs/_victory_rdna_port_buffers_port.md`) | Done — Safe/`-Port` off |
| Keep big buffers in local GDDR6 when PORT_BUFFERS | Yes (`shadow.rs`) | **Landed** with the switch | Done |
| GPU-side `place_copy` / card_steps fills from in-place (JOIN_PARTS stays live) | Commits `4c210de` / `5e6fec2` | **Landed** AMD | Done |
| `VICTORY_INPLACE=2` in fast preset | Preset | Best has levels; Safe keeps off | Opt-in only — do not default Safe |
| `BufferSweep` per-part cached spans | Enhanced (`f8eb38d`) | AMD struct has no part-span cache; NVIDIA has no `BufferSweep` | **Deferred** — separate `draw.rs` rewrite, not this slice |
| `DynamicBits` packed descriptor free-list | Yes | **Landed both** (`13e1f5e`; heap id kept) | Done — `docs/_victory_rdna_dynamicbits_land_many_port.md` |
| Parallel `texback::land_many` | Yes | **Landed both** (`e4250eb` / `af65a79`; XOR / modes kept) | Done — same doc. NVIDIA uses a scoped pool (no `land` module) |
| Single-pass `ask_once` / `ASK_SPREAD` / finer journal shards | Recent watch commits | Partial via PORT_GUARD Claims | Diff vs `_port_guard_claims_port.md` |
| `rdna-preset.json` fast: PORT_* + INPLACE=2 on | Default-on in their launcher | Conflicts Best Safe-first | **Ideas only** for Unsafe/AMD profile |

## Safe-first

Port **opt-in knobs only**. Do not import RDNA launcher defaults into `Play.ps1` Safe. AFMF / framegen claims are Adrenalin-side — out of scope.

## Status (2026-11-27)

`PORT_BUFFERS` + GDDR6 keep + in-place `place_copy` / `card_steps` landed in `engine-amd` only, opt-in. NVIDIA deferred: `engine/` has no `port.rs`, `host/place.rs`, or `host/card_steps.rs`. `DynamicBits` and parallel `land_many` landed in both engines (`docs/_victory_rdna_dynamicbits_land_many_port.md`). `rdna-preset.json` defaults were not ported. BufferSweep per-part spans, null templates, and `ask_once` journal shards were not ported. `Ahead::take` `#[cfg(test)]` from `b2917b4` was not ported (Best `ask_rest` still calls it).

## Suggested Best order

1. ~~Surgical `PORT_BUFFERS` + shadow GDDR6 keep + in-place `place_copy`/`card_steps`~~ — **landed** AMD, Safe off.
2. A/B prepare/settle/heap_buffers with `VICTORY_PORT_BUFFERS=1` off vs on.
3. ~~DynamicBits / `land_many`~~ — **landed** both engines. BufferSweep span cache still later.

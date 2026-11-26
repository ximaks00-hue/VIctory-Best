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
| Late writeback Owners | **Fixed** | per-flight when `WRITEBACK=1` — `dcc650d` / `5f9a2c3` |
| In-game A/B measured | **Not ready** | Dump available; no Best cadence yet |
| ASYNC pin rewrite | **Not ready** | Opt-in mitigates; full pin still open |
| RTV publish race | **Open** | `TODO(rtv-ring)` — needs per-submission claim window |
| Descriptor hot-path probe | **Open** | `record_key` ok; tagged_record/view still raw |
| Single monorepo GPU crate | **Not ready** | Intent — ARCHITECTURE |
| Root CI | **Not ready** | Nested engine gits |
| Visual parity (shadows/RT GI) | **Not ready** | Sky capture only |

## Backend tips

| Tree | HEAD | Role |
|---|---|---|
| `engine/` | `dcc650d` | NVIDIA |
| `engine-amd/` | `5f9a2c3` | AMD (+ `e87f434` xmem page_table) |
| Best root | `b420491`+ | Product shell |

## Product defaults (`Play.ps1`)

- Vendor: `auto` · Safe: on · Residency: on · Console: Series X (`-SeriesS` opt-in)
- RayTracing / Port: off

## Blockers to “correct product” complete

1. Playtest loop on dump (`docs/bench.md`)  
2. RTV ring claim-window fix  
3. Optional: monorepo GPU split  

## Explicit non-goals (this milestone)

- Merging NVIDIA/AMD GPU semantics  
- Shipping game files  
- Default-on incomplete PORT Claims / WRITEBACK / RAYS  

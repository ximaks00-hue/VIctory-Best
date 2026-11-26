# VIctory-Best — product status

**Updated:** 2026-11-26  
**Product face:** `README.md` · **Model:** `ARCHITECTURE.md`

## Readiness

| Area | State | Notes |
|---|---|---|
| Dual backends build | **Ready** | `engine/` + `engine-amd/` via `build-best.ps1` |
| One Play entry | **Ready** | `scripts/Play.ps1` (GameDir contract) |
| Safe-by-default | **Ready** | `-Unsafe` opt-in |
| GAME_DIR contract | **Ready** | `scripts/GameDir.ps1` (+ LinkExe for split dumps) |
| GUI over Play | **Ready** | `Best-Launcher.ps1` → Play.ps1 |
| In-game A/B measured | **Not ready** | Dump available; no Best cadence yet |
| ASYNC_SUBMIT pin rewrite | **Not ready** | Engines opt-in (`=1`); Safe default; pin rewrite still open |
| ASYNC default-on UAF | **Fixed** | `5cc0883` / `7527055` — was on-unless-0 |
| Single monorepo GPU crate | **Not ready** | Intent only — see ARCHITECTURE |
| Root CI | **Not ready** | Nested engine gits |
| Visual parity (shadows/RT GI) | **Not ready** | Sky capture only; raise/RT deferred |

## Backend tips

| Tree | HEAD | Role |
|---|---|---|
| `engine/` | `5cc0883` | NVIDIA backend (ASYNC opt-in) |
| `engine-amd/` | `7527055` | AMD backend (ASYNC opt-in) |
| Best root | `7a1fd55`+ | Product shell (+ `acb9ad9` script fixes) |

## Product defaults (`Play.ps1`)

- Vendor: `auto`
- Safe: on
- Residency: on
- Console: Series X (pass `-SeriesS` for pareto FPS preset)
- RayTracing / Port: off

## Blockers to “correct product” complete

1. Playtest loop on user dump (bench.md) with logged frame/removal metrics  
2. ASYNC_SUBMIT ownership rewrite (or accept Safe as permanent product mode)  
3. Optional: monorepo split (quality-of-life, not required for Play)

## Explicit non-goals (this milestone)

- Merging NVIDIA/AMD GPU semantics into one path  
- Shipping game files  
- Default-on incomplete PORT Claims / WRITEBACK / RAYS  

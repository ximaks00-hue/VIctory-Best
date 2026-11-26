# VIctory-Best — product architecture

**Product identity:** one Windows front-end that runs a user-supplied Xbox Series title dump through the best available VIctory backend for the host GPU.

**Not the product:** eight donor repos, audit markdown piles, or two unrelated CLIs.

## Shape (target = current intent)

```text
VIctory-Best/                 # product root (this repo)
  README.md                   # how to use the product
  docs/
    ARCHITECTURE.md           # this file — model
    STATUS.md                 # canonical readiness state
    COMPATIBILITY.md          # feature matrix / flags
    PROGRESS.md               # session engineering log (not the product face)
  scripts/
    Play.ps1                  # THE entry: GameDir → vendor → victory
    play-best.ps1             # engine preset implementation
    build-best.ps1            # build backends
    Best-Launcher.ps1         # GUI over Play
    GameDir.ps1               # GAME_DIR contract helpers
  engine/                     # NVIDIA backend (nested git, for now)
  engine-amd/                 # AMD backend (nested git, for now)
```

### Long-term monorepo (do not block shipping)

```text
crates/
  victory-core/     # HLE glue shared later
  victory-gpu/      # shared surface + nvidia/ + amd/ backends
apps/victory/       # one CLI --vendor
```

Until that split exists, **backends stay two trees**; the product surface is already one.

## Model

| Layer | Responsibility | Vendor-specific? |
|---|---|---|
| **Product shell** | GAME_DIR, Safe/Unsafe, Residency, cache/data dirs, build/play | No |
| **Preset** | measured env knobs per GPU family | Yes (tables in `play-best.ps1`) |
| **Backend** | `engine/` or `engine-amd/` binary | Yes |
| **Title dump** | user-owned; never in git | — |

### Dual backend (by design)

| Backend | Tree | When |
|---|---|---|
| NVIDIA | `engine/` | NVIDIA GPU (auto) or `-Vendor nvidia` |
| AMD | `engine-amd/` | AMD GPU (auto) or `-Vendor amd` |

Do **not** unify descriptor/signature semantics. Unify **product contract** only.

## GAME_DIR contract

A valid **GameDir** is a single folder that contains:

1. `game_scarlett_master.exe` (or the title executable named in `MicrosoftGame.Config`)
2. Title payload: at least `MicrosoftGame.Config` **or** one `*.rpf` / `gameos.xvd`

`VICTORY_GAME_DIR` is set to that folder. The binary is always `$GameDir\<exe>`.

If the user has a **split layout** (exe next to a data folder), `GameDir.ps1` may hardlink/copy the exe into the data folder so the contract holds. Derived caches stay under `%LOCALAPPDATA%\VIctory\` (outside the repo).

## Runtime modes

| Mode | Meaning |
|---|---|
| **Safe** (product default) | `ASYNC_SUBMIT=0` + related stabilisers. Pin rewrite landed; Safe keeps ASYNC off until product A/B. |
| **Unsafe** | Aggressive mid-risk; opt-in only. |
| **Residency** (product default in `Play.ps1`) | Measured memory pressure path (pareto-residency knobs). |
| **Port** | AMD `PORT_*` opt-in. Claims/GUARD_HOT landed, still off unless `VICTORY_PORT_GUARD=1` (`docs/_port_guard_claims_port.md`). NVIDIA has no port #6. |
| **RayTracing** | Off by default; dump-needed for removal bugs. |

Console profile: **Series X** = title-correct memory; **Series S** = performance preset (`-SeriesS`).

## Image (what the product is)

- Name: **VIctory-Best**
- Promise: best practical combination of donor work, behind one Play path, Safe-first
- Non-promise: one GPU codepath; piracy distribution; shipping title assets

## State

Canonical readiness: [`STATUS.md`](STATUS.md).  
Engineering diary: [`PROGRESS.md`](PROGRESS.md).  
Flags: [`COMPATIBILITY.md`](COMPATIBILITY.md).

# VIctory-Best

**Product:** one Play path over dual VIctory backends (NVIDIA + AMD) for a user-owned Xbox Series title dump.

| Doc | Role |
|---|---|
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Structure & model |
| [docs/STATUS.md](docs/STATUS.md) | Readiness (source of truth) |
| [docs/COMPATIBILITY.md](docs/COMPATIBILITY.md) | Flags / matrix |
| [ATTRIBUTION.md](ATTRIBUTION.md) | Donors & GPL-3 |

## Requirements

- Windows x64, AVX2 CPU, D3D12 GPU (SM 6.6 + mesh shaders)
- Rust + MSVC for builds
- **Your** complete GameDir (exe + `.rpf` / `MicrosoftGame.Config`) — never committed here

## Quick start

```powershell
cd "<this-repo>"

# 1) Build backends (short target dirs)
.\scripts\build-best.ps1 -Vendor both -Build diag

# 2) Play — product entry (Safe + Residency + Series X)
.\scripts\Play.ps1 -GameDir "D:\path\to\complete-dump"

# Split layout (exe outside dump folder):
.\scripts\Play.ps1 `
  -GameDir "D:\GTA 6\GTA6.Xbox.v1.0.2.1-CYBERLEEK" `
  -Exe     "D:\GTA 6\game_scarlett_master.exe" `
  -LinkExe
```

GUI: `.\scripts\Best-Launcher.ps1`

### Modes

| Flag | Effect |
|---|---|
| _(default)_ | Safe + Residency + Series X + vendor auto |
| `-Unsafe` | Aggressive mid-risk (`ASYNC_SUBMIT` on) |
| `-SeriesS` | Series S console profile (pareto FPS) |
| `-NoResidency` | Drop residency preset |
| `-Port` | AMD PORT_* opt-in |
| `-RayTracing` | Off unless asked; removal risk |

## Architecture (short)

```text
Play.ps1  →  GAME_DIR contract  →  play-best presets  →  engine/ | engine-amd/
```

Two GPU backends on purpose (descriptors / signatures diverge). The **product** is the shell + contract, not a forced GPU merge. Details: `docs/ARCHITECTURE.md`.

## Licence

Product & engines: GPL-3.0-or-later. Title assets are yours alone. XCL GPL-2 code is not copied.

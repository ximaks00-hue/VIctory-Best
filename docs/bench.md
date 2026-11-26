# Bench protocol (VIctory-Best)

Compare presets with the same save, same camera, warm pipeline cache.

**Product entry:** `.\scripts\Play.ps1 -GameDir <dump>` (Safe + Residency + Series X by default).

## Setup

1. Build: `.\scripts\build-best.ps1 -Vendor both -Build diag`
2. Ensure GameDir has exe + payload (`-LinkExe` if split layout).
3. Warm shaders once per backend (see engine README).
4. Launch via `Play.ps1` (or GUI).

## Scenes

| Scene | Why |
|---|---|
| Menus | Sanity: should stay ~30 fps |
| Prologue / first room | Light + textures |
| First boat mission | Water needs `VICTORY_TEXTURE_BACK=1` |
| City street (standing) | AMD PORT A/B |

## Metrics

- median / p95 frame time (world frames)
- draws / frame
- private RAM + dedicated VRAM
- dropped draws / pending pipelines
- session length until crash or `0x887A0005`

## A/B pairs

> Safe is the **product default**. “Best aggressive” is `-Unsafe`, not bare Play.

### NVIDIA

| Arm | Command |
|---|---|
| A product Safe | `Play.ps1 -GameDir … -Vendor nvidia` |
| B Unsafe | `Play.ps1 -GameDir … -Vendor nvidia -Unsafe` |
| C Series S | `Play.ps1 -GameDir … -Vendor nvidia -SeriesS` |
| D Recomp baseline | packaged pareto-residency exe on same GameDir |

### AMD

| Arm | Command |
|---|---|
| A product Safe | `Play.ps1 -GameDir … -Vendor amd` |
| B + PORT | `Play.ps1 -GameDir … -Vendor amd -Port` |
| C Unsafe | `Play.ps1 -GameDir … -Vendor amd -Unsafe` |

## Record template

```
date:
backend: engine | engine-amd
commit:
vendor / GPU / driver:
preset: Play defaults | Unsafe | Port | SeriesS | Recomp
scene:
median_ms:
p95_ms:
fps:
draws:
ram_gb:
vram_gb:
removal: none | 0x887A0005 @ Xm
notes:
```

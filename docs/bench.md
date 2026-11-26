# Bench protocol (VIctory-Best)

Compare presets with the same save, same camera, warm pipeline cache.

## Setup

1. Build: `.\scripts\build-best.ps1 -Vendor both -Build diag`
2. Warm shaders once per engine (`victory.exe shaders …` / `victory.exe warm --used` — see engine README).
3. Launch with `.\scripts\play-best.ps1`.

## Scenes

| Scene | Why |
|---|---|
| Menus | Sanity: should stay ~30 fps |
| Prologue / first room | Light + textures |
| First boat mission | Water needs `VICTORY_TEXTURE_BACK=1` |
| City street (standing) | AMD PORT A/B |

## Metrics to capture

From log / fps box / Task Manager:

- median / p95 frame time (world frames only)
- draws / frame
- private RAM + dedicated VRAM
- dropped draws / pending pipelines
- session length until crash or device removal (`0x887A0005`)

## A/B pairs

### NVIDIA (`engine` = victory-fork)

| Arm | Command |
|---|---|
| A baseline Safe | `play-best.ps1 -Vendor nvidia -Safe` |
| B Best | `play-best.ps1 -Vendor nvidia` |

Expected (fork README, RTX 4070 boat): Best ≈ 8.5–9.5 fps vs ~6.2–6.7 without `HEAP_WORKER`.

### AMD (`engine-amd` = 7900XTX)

| Arm | Command |
|---|---|
| A no PORT | `play-best.ps1 -Vendor amd` |
| B PORT | `play-best.ps1 -Vendor amd -Port` |

Expected (7900XTX README, city street RT off): PORT ≈ 53 ms (~19 fps) vs 57–75 ms without.

## Record template

```
date:
engine: engine | engine-amd
commit:
vendor / GPU / driver:
preset: nvidia|amd (+Safe|+Port|+RayTracing)
scene:
median_ms:
p95_ms:
fps:
draws:
ram_gb:
vram_gb:
notes:
```

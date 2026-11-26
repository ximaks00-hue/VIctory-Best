# Series S overlay plane blend (PercyScarlett → NVIDIA)

Surgical port of PercyScarlett `runtime/victory` two-plane present blend. GPL-3.0-or-later. Credit: **rpatty-dev/PercyScarlett** (ScarlettPort lineage). No game files. AMD already had `present_planes` + `compose::Composer`.

## Problem

Series S presents a game plane plus an overlay plane (UI / movies, often 3840×2160). Console display hardware composites them; PC must blend the second plane over the back buffer or UI/movies are missing / clipped.

## Landed

| Tree | Pieces |
|---|---|
| `engine/` (NVIDIA) | `victory-gpu` `host.rs`: `Blend` + `BLEND_HLSL` + optional overlay arg on `present`; `queue.rs`: full PresentX `Plane` stride, second-plane extract, blend call; two-plane presents skip `ASYNC_PRESENT` behind path |
| `engine-amd/` | unchanged (already `present_planes`) |

## Behaviour

1. Copy base texture → swap-chain back buffer.
2. If a second plane is present: fullscreen triangle samples the overlay SRV with premultiplied `ONE / INV_SRC_ALPHA` onto the back buffer as RT.
3. `fpsbox` still draws after blend (back buffer in `COPY_DEST`).
4. First successful blend logs once: `display output: blending overlay plane over base`.
5. Plane count / overlay presence logged when the combination changes: `present planes`.

## Env

None. Always on when the title passes `planes > 1`. Safe Play unchanged.

## Verify

- `cargo check -p victory-gpu` in `engine/` — OK
- In-game Series S: look for `present planes` + `blending overlay plane` once UI/movies present

## Not ported

- AMD-style `compose::Composer` / format conversion path (NVIDIA uses Percy’s lighter Blend)
- Overlay through `VICTORY_ASYNC_PRESENT=1` behind queue (falls back to sync present when `planes > 1`)

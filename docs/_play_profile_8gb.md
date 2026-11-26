# 8 GB NVIDIA play profile

Donor: Itsbatt/victory-unified `e20f64c` (GPL-3.0-or-later), `Play-GTA6-RTX3070.ps1`. Recipe only. No engine code copied, and no second launcher with a hardcoded game path.

```powershell
.\scripts\Play.ps1 -GameDir "D:\Games\GTA6" -Profile 8gb
.\scripts\Play.ps1 -GameDir "D:\Games\GTA6" -Profile rtx3070 -Unsafe
```

`rtx3070` is an alias of `8gb`. `-More` still wins over the profile.

## What Safe `-Profile 8gb` sets

Both engines already read these. Safe stays Safe: `VICTORY_ASYNC_SUBMIT` stays `0`.

| Knob | Profile | Why |
|---|---|---|
| `VICTORY_CARD_WINDOWS_MB` | `256` | Unified's cap on title-memory windows placed in VRAM. Engine default is `0` (no windows). |
| `VICTORY_TEXTURE_ROOM_PERCENT` | `95` | Unified's texture fill. Engine default is `90`, clamped to 50–97. |

Card-buffer caps are left at the engine default (minimum 1 MB, cap 1024 MB). That already matches unified. Best's `-Unsafe` NVIDIA path widens them to 64 KB minimum and 1280 MB; the profile puts that pair back to 1 MB / 1024 MB. AMD `-Unsafe` does not set those two, so the profile does not either.

Ambient, only when Residency is off (`-NoResidency`): `VICTORY_AMBIENT=0.8` and `VICTORY_AMBIENT_AIR=0.1`. Product Play turns Residency on, which sets `AMBIENT_AIR=1.5` and leaves NVIDIA `AMBIENT` at `0.6`. Unified's `0.1` air floor would undo that, so the profile does not touch either knob while Residency is on. `VICTORY_AMBIENT_SETTLE=250,3` is already the engine default when unset.

## What the profile does not set

Unified's default path (no `-Safe` on that script) turns these on. Best does not bake them into Safe or into `-Profile`.

| Unified knob | Best |
|---|---|
| `VICTORY_ASYNC_SUBMIT=1` | `-Unsafe` only. Safe forces `0`. |
| `VICTORY_PORT_GUARD=1` | AMD port #6, default off. Not NVIDIA. `-Port` does not set it (`PORT_CONSTANTS` and `PORT_DESCRIPTORS` only). |
| `VICTORY_PORT_JOURNAL=1` | AMD port #7, same rule as port #6. |
| `VICTORY_INPLACE` | Unified's script never sets it. This profile never sets it. |

To experiment with the guard pair, use the AMD binary, `-Unsafe`, and `-More @{ VICTORY_PORT_GUARD='1'; VICTORY_PORT_JOURNAL='1' }`. `-Port` is still required for constants and descriptors. Do not turn those on from the 8 GB profile.

Also not copied from the unified script:

- Hardcoded `E:\gta\game_scarlett_master.exe`, `C:\Repos-GTA6\victory-data`, auto `cargo build`, and the log tee. Best keeps `-GameDir` and the existing binary lookup.
- `VICTORY_OUTPUT=1920x1080`. Best has no output-size switch.
- `VICTORY_D3D12_ADAPTER=NVIDIA`. Vendor selects which Best binary runs. The env var is read by the AMD host, not by `engine/`.
- `VICTORY_PIPELINE_BOOK` and `VICTORY_AMBIENT_FALLBACK`. Pipeline book is AMD-only and stays off. Fallback is not a Best knob.
- Unified's always-on AMD play list on an NVIDIA process: `TEXTURE_NO_WAIT`, `RELAY_COPY`, `CARD_REHASH_RUNS`, `JOIN_COPIES`, `INDIRECT_WINDOW`, `CARD_STEPS`, `INDIRECT_BATCH`, `MAP_THREADS`, `TITLE_PRIORITIES`, `CARD_AWAKE`. NVIDIA relay stage 2 and `WIDE_BACK` are already engine defaults. Best NVIDIA play already sets `SHOW_AFTER=1`. `CARD_STEPS` is AMD-only.
- Unified's non-Safe CPU tune for a Ryzen 5 5600XT: `UNDER_THREADS=4`, `VIEW_THREADS=4`, `UPLOAD_AHEAD`, `SUBMIT_DEPTH=8`, `SUBMIT_FRAMES=0`, `LATE_WAIT_LISTS=16`, `THIN=0`. `VIEW_THREADS` already defaults to 4 on the NVIDIA readback path.
- `-ExperimentalPorts` (`PORT_CBV` included) and `-RayTracing`. Best `-Port` and `-RayTracing` are unchanged. `PORT_CBV` stays off.
- Unified `-Safe` clears `UNDER_WIDE` and `LAND_ECHO`. Best AMD Safe already does that, and also clears `HOIST_CLAMPS` and `STRETCH`.

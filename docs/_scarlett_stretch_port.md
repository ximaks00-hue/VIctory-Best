# Series S FSR4 → colour stretch (Percy / ScarlettPort)

Surgical port of PercyScarlett `runtime/victory` upscale stretch (ScarlettPort `over.rs` lineage). GPL-3.0-or-later. Credit: **ZigZagBoi1/ScarlettPort**, **rpatty-dev/PercyScarlett**. No game files. Not Belobug `VICTORY_STRETCH` (view-memory).

## Problem

Series S renders below output size and calls console FidelityFX FSR4. Those compute pipelines do not translate on PC → black world. Percy replaces `ffxDispatch` upscale with a bilinear colour stretch.

## Landed

| Tree | Pieces |
|---|---|
| `engine/` | `victory-gpu` `stretch.rs` + `list::upscale_stretch`; `victory-hle` `modules::ffx` (not in `all`); `apps/victory` `TakeDispatch` |
| `engine-amd/` | same; `taking_dispatch()` skipped when DexNom `fidelityfx::serving()` (`-Fsr`) |

## Env

| Var | Default | Effect |
|---|---|---|
| `VICTORY_UPSCALE_STRETCH` | on | `=0` disables TakeDispatch / stretch |

## Verify

- `cargo check -p victory-gpu -p victory-hle -p victory` (both trees)
- `cargo test -p victory-hle --lib modules::ffx` — 2 passed (NVIDIA); AMD lib-test has unrelated `media.rs` host-macro noise — `cargo check` OK

## Play path

Default on for Series S (and Series X if the title still hits Xbox FSR4 loader without DexNom HLE). Product `-SeriesS` needs no extra flag.

# klbf-lab `VICTORY_PS_HALVES` + `VICTORY_NAN_GUARD` (engine-amd)

Surgical port of PastiiJay/klbf-lab Lab 35 (`0c529ca`). GPL-3.0-or-later. Credit: **PastiiJay/klbf-lab** (and upstream purple/NaN notes). No game files.

## Landed (`engine-amd`)

| Piece | Where |
|---|---|
| `half_waves` + `set_host_pixel_wave` | `victory-shader` `emit/lower.rs` |
| Host probe | `victory-gpu` `host.rs` → `set_host_pixel_wave(WaveLaneCountMax)` |
| Cache keys | `shader_cache.rs` `VICTORY_PS_HALVES`, `VICTORY_NAN_GUARD` |
| Halves sites | `shape`, `mask_dword`, `first_live_lane`, `v_readlane_b32`, `v_mbcnt_*` |
| `nan_guard` | colour export (strict), typed image/buffer stores |

## Env (default on)

| Var | Off |
|---|---|
| `VICTORY_PS_HALVES` | `=0` |
| `VICTORY_NAN_GUARD` | `=0` |

Halves only when PS/VS, console wave32, `host_pixel_wave() > 32`.

## Verify

- `cargo check -p victory-shader -p victory-gpu`
- `cargo test -p victory-shader --lib a_wave32_pixel_ballot_on_a_64_lane_host_is_taken_per_half` — pass

## Not in this port

- NVIDIA `engine/` (wave max usually 32 → halves inert; NAN_GUARD optional follow-up)
- klbf prebuild / `PIPELINE_GATE_S` / water / FRAMEGEN

# AMD rebar copies — kelvaroq 0039

**Ported.** Commit `745a15807875e790b371a5e79e698c30973f6a67` on `feat/amd-rebar-copy` (`d:\GTA 6 inD3X\vt-amd-rebar`), parent engine-amd `main` `c61288c`.

`CARGO_TARGET_DIR=C:\vt-amd cargo check -p victory-gpu` finished `dev` clean (2026-11-26). No game run.

## Why it fit

AMD `host.rs` is split into `host/*.rs`, but GPU-upload allocation is still `Host::mapped_card_buffer` in `host.rs`, next to `video_memory` and `shared_buffer`. The rebar charge, destruction callback, and `rebar_copy` sit beside that method. Shadow placement is the same two sites as NVIDIA (`lookup` for title buffers, `loose` for windows). Nothing in the split had to be rewired, so this is not a half-port.

## Gate

`VICTORY_REBAR_COPIES_MB`, same contract as NVIDIA Best `71b652d`:

- Unset, or a value that does not parse, or `0`: no rebar copies. Placement stays the shared buffer, card copy, or `VICTORY_WINDOWS_BAR_MB` window.
- A positive number: that many mebibytes, capped at 12,288.
- A copy is made only while it fits under that cap, with a tenth of the local budget and `card_room_kept` + `targets_room_kept` still free. The charge is the size rounded up to the placement alignment, held until the resource's last release (`ID3DDestructionNotifier`).

Kelvaroq's patch defaults the cap to 2,048 MB. This port does not. Unset stays off, matching NVIDIA Best rather than the patch's default-on budget.

## What landed

| Piece | Behavior |
| --- | --- |
| `Host::rebar_copy` | Asks `mapped_card_buffer(size, true)` after the headroom check. Unordered access stays allowed so a UAV view over the window can still be made. |
| Residency | The buffer goes through AMD's `not_resident` / `resident` / `mapped` path. It does not copy NVIDIA's bare `CreateCommittedResource`. |
| `shadow::rebar_copies` / `rebar_for` | Opt-in budget and the one-buffer placement. |
| Title buffers | `register_buffer` records `read_only` when the title resource has no unordered-access flag. `lookup` tries a rebar copy after in-place and stretch, before the shared buffer and the card copy. Other `register` callers stay `read_only = false`. |
| Windows | `loose` tries rebar before `window_mapped_for` (`VICTORY_WINDOWS_BAR_MB`). Each switch keeps its own budget. |
| Slow CPU read | `Shadow::writing` counts a shader write of a rebar copy in `REBAR_READS` and warns. The snapshot and copy-back still run; they read write-combined memory. |

`Shadow.rebar` is separate from `Shadow.mapped`. The existing window-BAR counter is not charged for these copies.

## Left alone

- `VICTORY_BAKE_UPLOAD` and the bake list
- integer `d16` table strides (`VICTORY_TABLE_STRIDES`, `3d8f3fe`)
- PORT, THIN, HOIST, and FSR (`VICTORY_PORT_CONSTANTS`, thin lists, `VICTORY_HOIST_CLAMPS`, FidelityFX HLE)

## Donors

- **kelvaroq** `native/patches/0039-rebar-copies.patch`: the upload-heap copy, the destruction-callback charge, and the read-only buffer / window placement.
- **VIctory-Best NVIDIA** `71b652d` (`gpu: opt-in read-only copies in a GPU upload heap (kelvaroq 0039)`): the unset-means-off gate, `rebar_copy_fits`, and the shadow call sites this port follows.

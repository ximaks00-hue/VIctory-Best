# VICTORY_PORT_BUFFERS (AMD)

Donor: XaviFortes/VIctory-RDNA `2c5a395` (GPL-3.0-or-later). Commits `b2917b4` (place above 4 GiB + relay hazard), `4487275` (keep big buffers in GDDR6), `5e6fec2` (card_steps on in-place), `4c210de` (place_copy on in-place so `VICTORY_JOIN_PARTS` stays useful). Target: `engine-amd/crates/victory-gpu` only.

NVIDIA `engine/` has no `port.rs`, no `host/place.rs`, and no `host/card_steps.rs`. It was not touched.

## Landed (AMD, opt-in)

`VICTORY_PORT_BUFFERS=1` (exact `1`, default off) places contiguous-section title buffers **above 4 GiB** in place, the same way port #1 places the 32-bit graphics heap when `VICTORY_PORT_CONSTANTS=1`.

- `port::buffers_on` / `wanted(at, len, window)`. Below 4 GiB still requires port #1. Above 4 GiB requires this switch and `window == false` (constant/view windows stay on the 32-bit check; `draw::direct_constant` passes `window = true`).
- `open_region` above 4 GiB opens only the requested 64 KiB-aligned range, so a multi-GB section does not lock unused pages. Regions still refuse more than 512 MiB (`MOST`).
- `shadow::lookup` still calls `port::place_for` for small buffers and for anything that ends at or below 4 GiB. A **big** buffer that ends above 4 GiB stays on the existing card path (local GDDR6) so GPU-hot data is not placed over PCIe.
- In-place buffers below 4 GiB still skip `gpu_writes` (no flight wait on the shared constants heap). Above 4 GiB they set `written` and declare `Step::GpuWrite` so relay `line.written` tracks the hazard. `writing` / `copy_back` still no-op when `place` is set (no snapshot, no copy-back).
- Wide `hand_back` and relay landing skip in-place shadows, so those declarations are hazards only.
- `place_copy` accepts an in-place destination, and a shader-written in-place source counts as owned by the card. `Placed::prepare` does not CPU-write an in-place destination (the GPU copy is the write). `card_steps::holder` accepts an in-place host copy that actually spans the range, so GPU copies and fills stay on the card and `VICTORY_JOIN_PARTS` is not forced back to a CPU settle.

Off, `wanted` matches the old port #1 rule: nothing above 4 GiB, and nothing at all unless `VICTORY_PORT_CONSTANTS=1`. With both switches off there is no in-place shadow for these paths to touch.

## Switches

| Env | Default | Meaning |
|---|---|---|
| `VICTORY_PORT_BUFFERS` | off | Must be exactly `1`. Safe Play and `-Port` do not set it (`-Port` is `PORT_CONSTANTS` / `PORT_DESCRIPTORS` only) |
| `VICTORY_PORT_CONSTANTS` | off | Unchanged. Required for the below-4 GiB half |
| `VICTORY_INPLACE` | off | Unchanged. This slice does not set `=2` |
| `VICTORY_PORT_GUARD` | off | Unchanged. Not part of this slice |

## Not ported

- `watch.rs` `Ahead::take` `#[cfg(test)]` from `b2917b4`. In RDNA that method is test-only because `ask_rest` moved under `#[cfg(test)]` with the later `ask_once` / `ASK_SPREAD` work. Best still calls `take` from production `ask_rest`.
- `DynamicBits` and parallel `texback::land_many` — landed later, both engines (`docs/_victory_rdna_dynamicbits_land_many_port.md`). `rdna-preset.json` and any launcher default that turns `PORT_BUFFERS` / `INPLACE=2` / `PORT_GUARD` on were not imported.
- NVIDIA `engine/`.

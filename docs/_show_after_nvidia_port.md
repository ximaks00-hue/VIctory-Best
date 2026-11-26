# VICTORY_SHOW_AFTER on NVIDIA engine

Landed as `1051790` on `engine` main after [show-after](f4f81df8-d9f7-4a74-a921-6d210b286ccc) stalled with uncommitted WIP.

## Landed

- `descriptor/host.rs` — Flip queue, neutral hold, `texture_slot_show_after` / `texture_slots_flip`
- `draw.rs` — defer mirror on title lists; flip after texture pass
- `heap_worker.rs` / `host.rs` — honor show-after when publishing

Off unless `VICTORY_SHOW_AFTER` is set and not `=0`. NVIDIA `play-best` sets `=1`.

Opens the path for cool_fox bake-upload (`_coolfox_bake_port.md`).

## Credit

avatarmanz/VIctory-7900XTX / cool_fox (GPL-3.0-or-later).

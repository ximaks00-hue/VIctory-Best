# AMD bake-upload sync path

Port of NVIDIA Best `a9a056c` onto AMD `feat/amd-bake-upload` (from `ee8e49f`). codec-d/cool_fox (GPL-3.0-or-later) is the behavior; NVIDIA Best is the donor of this shape.

## Landed

- `VICTORY_BAKE_UPLOAD` — off unless set and not `0`. Off, the budgeted decoration-bake pass (`VICTORY_BAKE_TEXTURES_MS`, `VICTORY_BAKE_EXACT`) is unchanged.
- Dedicated host list for decoration-bake uploads. `execute_sync_internal` runs that list's deferred copies and staging refresh, signals the host fence, and waits. It does not call `before_sync`, does not settle the flight line, and does not store `FINISHED`.
- Real descriptors are written only after that fence (`prepare_bake_slot` / `publish_uploaded_slot`). The write is the show-after slot copy (`texture_slots_flip`: staged descriptor, then `put`) plus `note_buffer` under `PUBLISHING`, so the d16 stride word moves with the view and the slot is not queued again. It does not go through `mirror`, so `show_new_later` cannot put the stand-in back.
- In-flight show-after flips are settled first (`settle_for_fence` when any are waiting). Closed heap-worker lists are taken without `HostHeap::publish` and published after their own fence. Open-list show-after holds are copied onto the bake list.
- Residency admission uses the same bake floor as a budgeted bake (`admit_texture_pass`).

AMD has no separate `VICTORY_BAKE_SOURCES` pass; nothing was moved off the title list.

## Credit

codec-d/cool_fox. NVIDIA Best `a9a056c`.

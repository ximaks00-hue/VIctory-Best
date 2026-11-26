# flamingo skinning notes + OSD

Surgical port from realblastex/flamingo HEAD `89e131c` (GPL-3.0-or-later). No game files. No commit. Discord Rich Presence was not copied. `CARD_BUFFERS_MIN_KB` was already in Best and was left alone.

## Landed

### Mesh stride (`a6163f2`, both `victory-shader`)

A mesh group's id is multiplied by `max(threads, vertices, primitives)`. PSV0 runtime info version 2 stores the HLSL group as X, Y, and Z. Best read only X (`u32_at(d, 4 + 36)`), so an 8×8 group with 32 vertices and primitives used 32 instead of 64. `mesh_stride` multiplies X×Y×Z, falls back to the lane count when the runtime info is missing or zero, then takes the max with vertices and primitives. Test: `mesh_stride_takes_every_thread_dimension_and_the_outputs`.

### LDS atomics count as reads (`89e5d6c`, 7900XTX #204, both `emit/lower.rs`)

`lds_meetings` treated every non-`ds_read` as write-only. An atomic reads the word it changes, so a `ds_min_*` and a `ds_add_*` in one lane-branch region can run out of order when a console wave is split across two host waves. Atomics now set `reads` as well as `writes`. Plain `ds_write_b*` and `ds_write2*` stay write-only. A region whose only LDS ops are one commuting reduction (`ds_add_u32`, `ds_sub_u32`, `ds_and_b32`, `ds_or_b32`, `ds_xor_b32`, `ds_min_*`, `ds_max_*`) is still accepted. AMD's `VICTORY_LDS_FLAGS` / `lds_flag_region` path is unchanged and still runs after that skip. Test: `lds_atomics_of_two_kinds_in_a_lane_branch_need_ordering`.

### OSD (`osd.rs`, both `victory-gpu`)

GDI click-through overlay from flamingo, renamed `VICTORY_OSD` / `VICTORY_OSD_SAVE`. Default **off** (unset or `0` does not start the thread). `VICTORY_OSD=1` starts compact; `VICTORY_OSD=2` starts full. F9, while the game window is in front, cycles compact → full → off. Safe Play does not set it. `-Osd` on `scripts/Play.ps1`, `scripts/play-best.ps1`, and `engine-amd/scripts/play.ps1` sets `VICTORY_OSD=1`, the same way `-Panel` sets `VICTORY_PANEL=1`. The existing text panel stays. GPU load and temperature come from `nvml.dll` and stay blank when that library is absent (AMD and other cards still get FPS, RAM, VRAM, and the frame-cost lines). The present path calls `osd::frame` every presented frame and `osd::second` once a second from the same counters the frame line already swaps (AMD does that inside `meter_lines`). Pipeline made / refused and shaders that do not translate are counted for the full display (`overlay_counts`).

## Deferred

### Card-decode experiment (runs 237–238) — do not port

Flamingo's handoff (`flamingo/docs/handoff.md`, characters): wrong character meshes leave `CS_PedStandardSkinning_*` wrong. Run 236 copied skinning outputs after the frame's last skinning pass (125 passes, one frame). Fourteen meshes were wrong. Each of those reads a geometry buffer whose card copy is not decoded vertex streams (floats in the hundreds, a fill pattern, or another mesh), while title memory still holds an encoded container (`42 40 00 00 26 ...`). The meshes that come out right already have decoded streams on the card. So the decode reaches the card by some path other than a plain read of title memory, and for those fourteen it did not arrive. `VICTORY_PAGE_WRITES=all` did not change that (run 228).

Runs 237–238 forced **every** title buffer copy onto the card, in the list's order, instead of or as well as the copy in title memory. The whole scene went black, because that also rewrites ordinary per-frame copies. Flamingo reverted it. That experiment is not in Best.

Earlier, still open in the donor and not settled here: which meshes are wrong changes from run to run and does not follow the skinning variant; geometry and bone-remap views for a bad mesh matched title memory byte for byte (run 219), so that particular failure was the translated program or the driver, not a missing view. A body missing in the boat cutscene was also tied to skinning dispatches recorded after the pre-skinned cull, in a list submitted after the next present. `VICTORY_WAIT_FORCE=0` did not bring the body back.

### Dump hooks — not ported

`FLAMINGO_DUMP_AT`, `FLAMINGO_DUMP_RANGE`, `FLAMINGO_DUMP_SLOTS`, `FLAMINGO_DUMP_SLOT_WORD`, and `FLAMINGO_DUMP_TABLE_AT` sit inside flamingo's capture and draw paths (diagnostics plus `VICTORY_CAPTURE`). They are not a small rename onto Best's capture. Left in the donor. If they are ported later, name them `VICTORY_DUMP_*` and keep them behind the diagnostics feature.

### Not in this port

Discord Rich Presence. Water transmission volumetrics skip. The donor's default-on OSD (Best stays off until `-Osd` or `VICTORY_OSD=1` / `2`).

## Next steps (skinning)

1. Do not repeat "every buffer copy on the card."
2. The donor's next narrower test: only copies into buffers that view-heap buffer views read, and only those, in list order. Compare the card bytes of the fourteen bad geometry buffers before and after, without changing copies the rest of the frame uses.
3. Record title buffer copies in an op dump and capture the frames where characters stream in, to see which copy writes the decoded streams and why fourteen buffers stay stale.
4. Replay one bad `CS_PedStandardSkinning` dispatch from a dump on WARP and on the card (run 219's open question: translator versus driver) once a dump exists. Best has no `VICTORY_DUMP_AT` yet; that hook is the small diagnostics-only follow-up, named `VICTORY_*`, not a behavior change.
5. Keep Safe defaults. Any copy-path change stays opt-in and off until a capture shows the fourteen buffers and the rest of the scene still draws.

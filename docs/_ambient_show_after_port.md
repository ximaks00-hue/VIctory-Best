# VICTORY_AMBIENT / VICTORY_SHOW_AFTER (NVIDIA engine)

Branch `feat/ambient-show-after` on `engine`, from `main` `bbed590`.
Commit `92482d6e741665098d82f260d9d460fa1a1afc8c`.

Worktree: `d:\GTA 6 inD3X\vt-ambient-engine` (the `engine` checkout was on another agent's branch).

`cargo check -p victory-gpu` passed. `cargo test -p victory-gpu --lib ambient::tests` passed (3): settings, role names, and the stand-in compute passes compile on the host.

## VICTORY_AMBIENT — ported

Copied `engine-amd/crates/victory-gpu/src/ambient.rs` (same module as avatarmanz/VIctory-7900XTX). Wired only at the compute dispatch:

- `lib.rs` — `mod ambient`
- `pipeline.rs` — compute containers named `CS_ScreenProbes_TemporalResolve`, `CS_CacheScreenSpaceRadiance`, or `CS_AccumulateLocalLightInscatteringVolume` get a role
- `draw.rs` — after `Dispatch`, if `ambient::on()`, record the stand-in and clear the cached compute pipeline and root signature so the next dispatch binds again. Fresh descriptor tables for that dispatch are remembered so the stand-in samples the host slots, not the title's byte offset. Mesh launch and `ExecuteIndirect` are untouched.

Settle is inside that module (`VICTORY_AMBIENT_SETTLE`, default `250,3` when unset; `0` is the old per-frame 0.04). It was not a separate helper.

The constant path (`VICTORY_AMBIENT=constant:<level>`) and the crease shade are beloooo's find (VIctory-Belobug-AMD, 06031237, 4f45ab88, cd9f78ce), as the module comment already says. The estimate, air bound, and clock settle are the 7900XTX stand-in.

One adaptation: this tree has no light probe, so the shader's probe word is 0. `probe_buffers` / `CELLS_AT` stay in the file and are unused. The stand-in still turns off while `pipeline::builder_runs()` is true (`VICTORY_BVH_BUILDER=1` and the builder is not stopped).

`play-best.ps1` already sets `VICTORY_AMBIENT=0.6` for NVIDIA and `0.8` for AMD. Those values are read. Unset `VICTORY_AMBIENT_SETTLE` uses 250 ms and jump factor 3.

## VICTORY_SHOW_AFTER — not ported

`play-best.ps1` sets `VICTORY_SHOW_AFTER=1` in the shared block (both vendors). The NVIDIA engine does not read it. Setting it is a no-op there.

The AMD feature is not a flag next to an existing publish. In `engine-amd`, `VIctory-7900XTX`, and `VIctory-Belobug-AMD` it is the same mechanism:

- `descriptor/host.rs`: `show_after`, a 1x1 neutral texture, `Flip` records, `texture_slot_show_after` / `show_ahead` / `mirror_after`, and `texture_slots_flip` once the upload submission has finished
- `draw.rs` texture pass: a slot that does not already show that texture is held on the neutral view until the upload list completes, including the upload-ahead job path

That code calls AMD-only pieces this engine does not have (`texture::ahead`, `pool::fresh`, `texlate`, `made.lock` / `quick_is` / `put` / `clear_twin`). NVIDIA publication is `HostHeap::mirror` at once in `heap_textures`, and `HostHeap::publish` from the heap worker, on top of the VItoriaBr slot queue (`SLOT_VIEWS`, `made_now`, dynamic tables, `texture_slot_tabled`). Delaying the view means intercepting those writes and keeping a flip queue across submissions. That is a rewrite of the slot lifetime in `descriptor/host.rs`, not a copy of `show_after()`. No donor has a NVIDIA-shaped version. Belobug is the same AMD flip queue, a bit earlier in the file.

## play-best

Do not drop `VICTORY_AMBIENT` on the NVIDIA side.

`VICTORY_SHOW_AFTER` should leave the shared settings and be set only for AMD (`engine-amd` honors it). Leaving `=1` on NVIDIA does not change behavior; it claims a guard this tree does not implement.

# Sampler phi dual (Wave B #12)

**Date:** 2026-11-26  
**Donor:** victory-fork `e4245f3` (PR **#1112**, two-sampler branches) / cool_fox; **mirrored from Best AMD** `engine-amd/.../emit/lower.rs` (`sampler_phi_choice`, sample `call_sample`).  
**Target:** `engine/crates/victory-shader/src/emit/lower.rs` only. AMD not edited.  
**Policy:** surgical. Cube LOD / `_cl` and mesh corner `0x1FF` left as landed in `_nvidia_translator_catchup_port.md`.

## What landed

A control-flow phi whose incoming values are immediate sampler constants used to lower as one heap handle (`descriptor_phi` only accepts loaded descriptors, so a phi of constants failed or collapsed). NVIDIA now:

1. `register_sampler` — one static slot per immediate, and a second slot when the same words are used both as a comparison sampler and not. `handle` for `Source::Constant` samplers goes through this (the old shortcut that forced a shared slot to comparison-only is gone).
2. `sampler_phi_choice` / `collect_constant_samplers` / `sampler_index_phi` — one distinct constant stays a single `sampler_handle`; two or more become a uniform `i32` phi of indices.
3. Sample and gather opcodes that take a sampler (`sample`, `sampleLevel`, `sampleBias`, `sampleGrad`, `sampleCmp`, `textureGather`, including the cube `sampleLevel` LOD path) go through `call_sample`. A resolved multi-sampler phi emits one sample per static register and phis the four channels in a merge block. A single constant or a non-constant phi still emits one op (the latter via `handle` / `descriptor_phi`, as before).

Cube gradient LOD stays DXIL log2, and `_cl` is still `max(lod, clamp)` before `sampleLevel`. Mesh `emit_indices` mask stays `0x1FF`.

d16 packing of a sample result uses the current block (`self.cur`), which `call_sample` sets to the merge. A non-phi sample is unchanged (`cur` is still the sample block). AMD still packs d16 in the pre-branch block; that was not copied.

## Same gaps as AMD (not extra holes)

| Opcode | Behavior |
|---|---|
| `image_get_lod` (`calculateLOD`, 81) | Uses the first static handle only. Returns before `call_sample`. NVIDIA array-slice undefs (VItoriaBr) kept. |
| `image_gather4_l` / `_l_o` on 2D | Four `textureLoad`s. The sampler is not read (level is explicit). |
| `image_load` / `image_get_resinfo` / stores | No sampler operand. |
| Phi that is not all immediate constants | `sampler_phi_choice` fails; `handle` → `descriptor_phi`. Mixed constant and loaded predecessors still fail. |

## Tests

No donor test names a sampler phi (AMD `victory-shader`, cool_fox, victory-fork). `diff_tests` “immediate samplers” is two root samplers, not a phi of immediates. Not copied.

## Verify

```text
cargo check -p victory-shader -p victory-gpu --message-format=short
```

`engine/` with `CARGO_TARGET_DIR=C:\vt-eng`: finished, exit 0.

# VI-BR-PORT RT miss + face bake by name

Surgical port from `d:\GTA 6 inD3X\VI-BR-PORT` HEAD `a31b9b1` (edsuuu/VI-BR-PORT, GPL-3.0-or-later) into both Best engines. No commit/push.

Every new switch is off unless set to `1`. Face bake by name is always on: it is which program bakes a face, not a speed switch. `VICTORY_BVH_NO_HIT` is unchanged and does not skip passes.

## Landed (both `engine/` and `engine-amd/`)

The AMD tree has the same pipeline dispatch, indirect execute, bake-hash check, and `image_bvh_*` lowering, so the same edits landed there. AMD had no `VICTORY_BVH_NO_HIT` path; `VICTORY_RT_MISS` is the only always-miss translation on that tree.

- **`VICTORY_RT_MISS=1`** — node test returns no child for a box and a triangle miss otherwise, and reads nothing. Shader cache keys on the switch (`VICTORY_SHADER_SWITCHES` scans the translator). With the structure builder off (`VICTORY_BVH_BUILDER` unset or not `1`), compute passes that only serve rays are not dispatched:
  - skin / hair VB: `CSComputeSkinning*`, `CSGenerateHairVB` (restore `VICTORY_RT_SKIN=1`)
  - resolve: `CS_RaytracingResolve*` (`VICTORY_RT_RESOLVE=1`)
  - probe activate: `CS_ScreenProbes_ActivateRays*` (`VICTORY_ACTIVATE_RAYS=1`)
  - BVH trace: `CS_ScreenProbes_TraceRays*` with `_BVH`, and `CS_RaytraceVBuffer*` that is not `Voxels` (`VICTORY_RT_TRACE=1`). `Fallback` and `Voxels` still run. Picture skinning (`CS_PedStandardSkinning*`, `CS_PosOnlyLodSkinning*`, `computeclothSkinning`) still runs.
- **`VICTORY_SKIP_RT_SHADOW=1`** — also leave out `CS_GenerateShadowMasks_Raytraced`, `CS_RTShadowTrace`, `CS_RaytraceShadows`, and only while `VICTORY_RT_MISS=1` and the builder is off. `VICTORY_RT_SHADOW=1` runs them anyway. Default is to keep those passes.
- **Face bake by name** — `pipeline.rs` `bakes()` treats containers containing `PS_DecorationBlend_` or `PS_BakeDecorations_` as decoration bakes. The four hash-16 names in `draw.rs` `BAKE_PIXEL_SHADERS` stay. A draw is a bake if either matches, so `PS_DecorationBlend_0011` (the cutscene face the hash list missed) still gets the bake texture pass.

## Deferred (this slice)

`CARD_COMPARE_JOIN`, `CARD_AWAKE` defaults, `KEYS_FILE` / `ICON`, `SHOW_AFTER` default flip, dirty-list compact, `PORT_CONSTANTS` (already in Best).

## Verify

```text
cd engine; $env:CARGO_TARGET_DIR='C:\vt-eng'; cargo check -p victory-gpu --message-format=short
cargo test -p victory-gpu --lib programs_are_known_by_name -- --test-threads=1
```

AMD mirror: same commands from `engine-amd` with `CARGO_TARGET_DIR=C:\vt-amd`.

| Tree | `cargo check -p victory-gpu` | `programs_are_known_by_name` |
|---|---|---|
| `engine/` `C:\vt-eng` | exit 0 | 2 passed (`bake_programs_are_known_by_name`, `ray_programs_are_known_by_name`) |
| `engine-amd/` `C:\vt-amd` | exit 0 | 2 passed (same). Pre-existing test warnings: `ambient::bounds`, `State::tables` unused |

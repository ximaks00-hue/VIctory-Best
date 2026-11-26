# Depth-shaded ambient resolve

Opt-in. Both `engine/` and `engine-amd/`. Default **off**. No Play wiring.

Credit: beloooo / VIctory-Belobug-AMD `0603123`..`cd9f78c` (GPL-3.0-or-later), staged by uiliannn/VItoriaBr `d0af132` and cocainebunnylaboratories/cblvictoryvi `0d6022c`. Shader and resolve checks follow the CBL staging of that Belobug pass. Sky-dome tint, reflection floor, and the CBL upload scheduler were not copied.

## `VICTORY_AMBIENT_DEPTH=1`

After `CS_ScreenProbes_TemporalResolve`, when the stand-in did not already write that resolve, the indirect diffuse image is replaced by a constant (`0.6`, tint `1, 0.98, 0.94`) shaded by depth occlusion (16 taps). Unset, or any value other than `1`, does nothing.

The existing stand-in is unchanged:

- `VICTORY_AMBIENT` (estimate or `constant:`)
- `VICTORY_AMBIENT_SKY`
- `VICTORY_AMBIENT_RT`

If that stand-in records the resolve, this pass logs once `depth-shaded ambient left the resolve to the stand-in` and does not overwrite it. Leave `VICTORY_AMBIENT` and `VICTORY_AMBIENT_RT` unset to take the Belobug floor.

## Resolve hook

The depth binding must be one single-sample `R32_FLOAT_X8X24` texture2D view (mip 0, subresource word 0) at the resolve's depth table slot. Light is `R32_UINT` UAV, same width and height, one sample. Descriptors for the pass are created on a heap the command list keeps.

If that depth view is missing or rejected, the pass records nothing and logs once:

`ambient skipped: missing depth view`

A view that matches but whose host textures are the wrong format, sample count, or size logs once `ambient skipped: unsupported light or depth`. The first successful record logs `depth-shaded ambient pass recorded` with the target size.

## Not ported

CBL upload scheduler, mesh-trial notes, and the later VItoriaBr sky-dome tint / reflection floor.

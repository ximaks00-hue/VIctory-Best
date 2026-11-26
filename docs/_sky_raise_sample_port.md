# Sky sample in ambient raise

Both `engine/` and `engine-amd/` `victory-gpu` `ambient.rs`. Donor sample math and SRV: VItoriaBr `from_around` (Neptune_VI is the same mean). Best still estimates with keep / mean / place / gather / raise, plus air. Only raise and the resolve bind changed. The ray builder stays off unless `builder_runs()` is already on; the stand-in stays off in that case.

## Shader

Raise root signature is 18 root constants (was 15) plus a new `DescriptorTable(SRV(t1))` after the existing parameters, so root indices 0–5 are unchanged. `t1` is `Texture2DArray<float4> sky`. `gain`, `least`, and `power` are the last three constants.

`from_around()` averages an 8×8 grid of the paraboloid (sun texels clamped), then the VItoriaBr hue and `gain * pow(luma, power) + least`. Lane 0 computes it into group memory when `gain > 0`, before any thread returns. After `found` (estimate or `constant:`), `found = max(found, sky_mean * open)`. `gain <= 0` does not read `sky`.

## Bind

`sky_for_raise()` is used. On resolve, when gain is above 0, `HostList::settle` moves the held sky to `NON_PIXEL_SHADER_RESOURCE` and the list keeps it. A shader-visible heap on the pass (256 slots × depth SRV, light UAV, sky SRV) gets the three views. One heap can be bound, so raise’s depth and light are viewed there too; they do not need a free run next to depth in the title heap. Root parameter 6 is that sky table. Place and gather still run on the title heap first.

No sky, or gain 0: the three constants stay 0 and `t1` is left unset. The next title bind sees a heap id that cannot match and puts the title heap back.

## `VICTORY_AMBIENT_SKY`

| Value | Capture and sample |
| --- | --- |
| Unset, and `VICTORY_AMBIENT` is on (builder off) | On, `[0.36, 0.05, 0.4]` |
| Unset, ambient off | Off |
| Empty or `off` | Off |
| `gain,least,power` | Those values; blank fields keep the defaults |

## Engines

Both call `HostList::settle` (`pub(crate)` on each `host.rs`). That records the barrier. Best does not have Neptune’s `transition_copy`. AMD still writes `words[11]` from `lightprobe::on()`; NVIDIA leaves that word 0.

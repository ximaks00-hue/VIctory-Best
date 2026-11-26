# vilocity native: histogram group sync + D16 bits

Surgical port from voidopcode/vilocity HEAD `e9b8699`, **`native/` only** (crates `vilocity-shader` / `vilocity-gpu`). GPL-3.0-or-later, same terms as both Best trees. No game files. No commit.

## GPL-2 fence

`vilocity/compat/` is GPL-2. It was not copied, not adapted, and not used as a source for these changes. Launcher Discord, `MAX_FPS`, and mouse-clip were left in the donor.

## Landed

### `VICTORY_GROUP_SYNC_FULL` (both `victory-shader` trees)

Best had no per-program full group barrier. Automatic `VICTORY_GROUP_SYNC` already waits for groups larger than one console wave, and drops the wait only for a divergent barrier in a single-console-wave group on a host narrower than 64 lanes. The exposure histogram (`ComputeAverageDepthWeightedLuminanceFromHistogramCS`, name substring `LuminanceFromHistogram`) is the daylight failure on 32-lane cards when that wait is missing: thread 0 writes the prefix into group-shared memory, the barrier is fence-only, bins 32 and up read zeros, and exposure stays at its top.

`translate` now sets a thread-local for containers whose wrapped program name holds one of the donor's default substrings, and `group_sync()` returns mode `2` (every barrier waits) for that translation. The default list, mapped from `VILOCITY_GROUP_SYNC_FULL`:

`CS_Shadow`, `RasterClassification`, `Skinning`, `BatchCull`, `CS_HairTile`, `CS_SSS`, `Blendshape`, `StickyLips`, `EyeCap`, `LuminanceFromHistogram`.

`VICTORY_GROUP_SYNC_FULL=none` selects no program. Any other comma-separated list replaces the default. `CS_GenerateShadowMasks` stays off the default list (donor: a full wait there cost the card without changing the picture).

NVIDIA's shader-cache fingerprint picks the switch up from the shader sources. AMD's `shader_cache` key lists `VICTORY_GROUP_SYNC_FULL` and `VICTORY_D16_BITS` explicitly so a warm cache is not served the previous DXIL (`TRANSLATOR_VERSION` stays 1).

### `VICTORY_D16_BITS` (both trees, default on)

Best already kept 16-bit channels on table half-views (`half_views`, NVIDIA) and on views whose stride word carries `VIEW_INTEGER` / `VIEW_SIGNED` (cool_fox). AMD tbuffer loads with a numeric format still use `d16_channels`.

The gap was a d16 **load or gather** with no view-kind word (images, and typed buffer loads whose descriptor is not a table integer view): the float load was always rounded with `legacyF32ToF16`, which turns a 16-bit integer passed through a float view into 0 or NaN. `d16_bits` keeps the low 16 bits when the 32-bit pattern is a tiny denormal (`<= 0xFFFF`) or a sign-extended negative (`> 0xFFFF7FFF`), and converts every other value as before. `VICTORY_D16_BITS=0` always converts. Samples are unchanged. Stores are unchanged.

## Deferred

### `VICTORY_HALF_VIEWS`

Donor `VILOCITY_HALF_VIEWS` defaults on and records table places that move 16-bit halves as unsigned integers (`HostShader::half_views`). NVIDIA Best already does that in `Lower::run` with no off switch: `halves_only = places_read_as_halves()`. The frozen-face default is already the donor's default. The `=0` kill switch was not added.

AMD Best has no `half_views` field and no NVIDIA "float view reads zeros" path. Porting the whole table-half host binding would be a new subsystem, not a missing line in the donor's NVIDIA translator. Not ported.

### Not in this port

`compat/`, Discord, `MAX_FPS`, DualSense (already in Best), mouse-clip, `VILOCITY_SLOTS_AT_SUBMIT`.

## Check

Separate `CARGO_TARGET_DIR`: `engine/target` and `engine-amd/target`. No commit.

- `cargo check -p victory-shader -p victory-gpu` — both trees, dev profile, finished. Pre-existing `fetch_update` deprecation warnings in `victory-gpu` only.
- `cargo test -p victory-shader --lib sync_full` — 2 passed on each tree (`sync_full_names_cover_the_exposure_histogram`, `sync_full_forces_group_sync_mode_two`).
- AMD `cargo test -p victory-shader --lib tbuffer_d16` — `tbuffer_d16_loads_pack_two_channels_per_dword` passed (known-format path still uses `d16_channels`).
- NVIDIA `typed_d16_table_uav_roundtrip_uint_sint_and_float` fails on this machine at the SINT **store** with the same values after the buffer `d16_bits` branch is removed. That case still has a view-kind word, so it does not take the new branch. Not a regression from this port.

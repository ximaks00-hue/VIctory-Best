# cool_fox correctness port — blendshape / sparse / table_extents

Surgical GPL-3 port from `d:\GTA 6 inD3X\cool_fox` @ `776b73e` into both Best engines. No commit/push in this wave. No game files.

Donor commits (landed earlier in cool_fox; present at pin `776b73e`):

| Item | cool_fox commit |
|---|---|
| Blendshape `required_initialization` | `700fc78` |
| Sparse mip + `TextureReady` | `6ad1eff` |
| Shared `table_extents` | `8eb4f32` |

## Landed (both `engine/` + `engine-amd/`)

### 1. Blendshape `required_initialization` (`pipeline/make.rs`)

- Flag `CS_ComputeBlendshapeMappings` compute producers.
- On first use, force-complete past the shared frame compile budget (`make()` / wait on `DONE`), so a missed head mapping cannot leave later skinning uninitialized.
- `early()` starts these at `REQUESTED` priority.
- **Not ported:** cool_fox `scene_input` bake/hash list (surgical only). AMD ORs the flag into `screen` for queue priority without importing that list.

### 2. Sparse mip + `TextureReady`

- `resource.rs`: `streamed_mip_levels` — Address|placed read-only 2D chains; `hosted` uses it for reserved mip tiles.
- AMD `host_texture_as`: skip pool path when `reserved` so CreateReservedResource is reached.
- `host.rs`: `Step::TextureReady` + `defer_texture_ready`; execute flushes prior refreshes then refreshes this staging before the on-demand mip-mask consumer.
- `texture.rs` `upload_from`: on-demand path uses `defer_texture_ready`.
- AMD: `fill_unlocked \|\| on_demand` first-fill; `card_steps.rs` + `place.rs` treat TextureReady as a texture read.
- **NVIDIA skip:** no `fill_unlocked`/`fills` staging path — only Ready defer/execute + streamed mips.

### 3. Shared `table_extents` / `tables_with_extents` (`draw.rs`)

- **AMD:** near-1:1 cool_fox — `TableGroup::snapshot_*`, `table_extents`, `tables_with_extents`, `own_count` title mirroring, shared-stage read_view.
- **NVIDIA:** adapted onto UsedResource/`tables` API — always-on `table_extents` across stages; `tables_with_extents` takes max extent; existing opt-in `VICTORY_TABLE_STAGES` spans kept as overlay.

## Explicitly skipped

- PORT Claims / GUARD_HOT / ambient default-on / `SLOT_VIEW_ADDRESSES` (donor tip also has view-address work — out of scope).
- cool_fox descriptor-host “largest_free” warn + GPU integration tests for sparse/table_extents (optional follow-up).
- Wholesale `scene_input` producer hash list.

## Check

```text
cargo check -p victory-gpu   # from engine/ and engine-amd/
```

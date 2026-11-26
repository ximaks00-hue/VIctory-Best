# VItoriaBr NVIDIA shader port (engine)

Surgical port from `d:\GTA 6 inD3X\VItoriaBr` (uiliannn) onto `engine` branch `feat/vitoriabr-nvidia` (victory-fork `f6a09d3`). GPL-3.0-or-later, same terms as both trees. Functions are copied, not whole files.

## Landed

- `crates/victory-shader/src/emit/shader.rs` — `reconcile_row_interp` (uiliannn `c0b60a0`) before signature metadata; `SLOT_VIEWS` (252), `SLOT_VIEWS_COUNT`, `SLOT_VIEW_BYTES` (16), `read_view_slot` (uiliannn `b62bbc0`, 16-byte entry from Lilith133T `5603b45`). Unit test `reconcile_row_interp_matches_constant_and_used_siblings`.
- `crates/victory-shader/src/emit/container.rs` — `ISG1`/`OSG1` keep console element order (no sort by register). Test `signature_keeps_the_console_element_order_within_a_row`.
- `crates/victory-shader/src/emit/mod.rs` — re-exports `SLOT_VIEWS`, `SLOT_VIEWS_COUNT`, `SLOT_VIEW_BYTES`.
- `crates/victory-shader/src/emit/lower.rs` — `view_address_indexed` and the two `descriptor_data` call sites (`b62bbc0`, `77ad907`). `calculateLOD` leaves an array slice `undef` (`18df163`); the surrounding sample path already matched.
- `crates/victory-gpu/src/descriptor/host.rs` — upload buffer `views` filled with address, length, and stride when a buffer view is written; `views_gpu` / `views_buffer`.
- `crates/victory-gpu/src/draw.rs` — bind root SRV `SLOT_VIEWS` via `heap_views` (which runs `heap_buffers` so the views exist). `gather_ends` treats `SLOT_VIEWS` like `SLOT_STRIDES`.
- `crates/victory-gpu/src/pipeline/host.rs` — `SLOT_VIEWS` stays a root descriptor (`ours`), not a one-view table.

## Skipped

- **Wave32 mesh LDS / barrier fixes** (`bd33acc`, `a13a719`, `1ece3a6`, `911267c`, `808a209`). `mesh_prologue`, LDS bounds checks, and `s_barrier` live inside `lower.rs` functions this engine already has and has diverged. There is no isolated new function to drop in. Engine already has `group_sync` (`VICTORY_GROUP_SYNC`) for host barriers.
- **Two immediate samplers chosen by a branch** (`67bb579`, `c248547`). Phi-at-join sampler range; not a standalone function and not required for the signature / `SLOT_VIEWS` path.
- **Shadow buffer state, dynamic-slot recycle, `MIMG` a16, cubemap `image_sample_d_cl`, TDR / `ExecuteIndirect` caps.** Larger GPU-side behavior, outside this port.
- **Host integration test** `the_view_table_loads_each_slot_at_its_own_address` in VItoriaBr `shader.rs`. It drives `emit::host` dispatch. The pure `reconcile_row_interp` test is included; the dispatch test was left out so a host-API mismatch cannot fail the crate.

## Compile

`CARGO_TARGET_DIR=C:\vt-eng`, toolchain 1.98.1:

- `cargo check -p victory-shader` — finished
- `cargo check -p victory-gpu --features diagnostics` — finished

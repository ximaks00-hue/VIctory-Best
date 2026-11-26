# Marvisak depth_bounds port (both engines)

Surgical port of gap-audit rank 14 from Marvisak-VIctory `842b0cb` (*GPU: the depth bounds test reaches the host*, PR #158). GPL-3.0-or-later, same terms as both trees. No game files.

Source: `d:\GTA 6 inD3X\Marvisak-VIctory` — `crates/victory-gpu/src/pipeline/depth_bounds_test.rs` and the draw/list/host deltas from that commit.

Bases: NVIDIA `engine` `71b652d` (*kelvaroq 0039 rebar*); AMD `engine-amd` `ef8193a` (*mesh launch*). Both were on `main` at those SHAs when branched.

## Landed

Worktrees: `d:\GTA 6 inD3X\vt-eng-depth`, `d:\GTA 6 inD3X\vt-amd-depth`, branch `feat/depth-bounds`.

| Tree | Branch | Base | Commit |
| --- | --- | --- | --- |
| `engine` (NVIDIA) | `feat/depth-bounds` | `71b652d` | `479be60` |
| `engine-amd` | `feat/depth-bounds` | `ef8193a` | `d883950` |

### Already on product `main` (not re-landed)

Both engines already carried the bulk of Marvisak #158 before this port:

- Kind-21 (`DEPTH_STENCIL1`) stream read, `depth_bounds` in the pipeline library key, `graphics_depth_bounds_pipeline` / mesh depth-bounds PSO streams, hardware gate via `Host::depth_bounds()` (`D3D12_OPTIONS2.DepthBoundsTestSupported`, logged once).
- Title `OMSetDepthBounds` vtable slot, `draw::depth_bounds`, `State::set_depth_bounds` + `replay`.
- `depth_bounds_pipeline_loads_and_filters_draws` in `pipeline/host.rs` (skips without GPU support, WARP, or `dxc`).

Unsupported GPUs: pipelines that request the test fall back to plain depth-stencil; `OMSetDepthBounds` is not called when `depth_bounds()` is false.

### This port adds

- `crates/victory-gpu/src/pipeline/depth_bounds_test.rs` — stream-state regression (`depth_bounds_flag_changes_the_stream_state`) and title-entry draw (`depth_bounds_control_a_title_draw`, D3DCompile vertex only; skips without a host device).
- `list::has_newer_table` for the draw test’s vtable offsets.
- `host::warn_depth_bounds` (once) when the title sets bounds on an unsupported GPU.
- `draw::prepare`: re-apply stored depth bounds after `SetPipelineState` on graphics draws (including after the indirect clamp clears the bound pipeline).

No new env flags: behavior stays on when the GPU reports support, off otherwise (same as upstream Marvisak).

## Compile

`CARGO_TARGET_DIR=C:\vt-eng-depth` / `C:\vt-amd-depth`, from each worktree:

- `cargo check -p victory-gpu` — finished
- `cargo check -p victory-gpu --tests` — finished (typecheck only; GPU tests not executed)

Optional GPU verification (not run here):

```text
cargo test -p victory-gpu depth_bounds -- --ignored
```

## Not ported from Marvisak

- `HostList::depth_bounds` cached `ID3D12GraphicsCommandList1` — product trees cast at call time in `draw::depth_bounds`.
- `depth_bounds_supported` field on `Host` — product uses `Host::depth_bounds()` `OnceLock` probe instead.
- Mesh-dispatch variant of `depth_bounds_control_a_title_draw` (dropped upstream in Marvisak for maintainer policy).

No game run.
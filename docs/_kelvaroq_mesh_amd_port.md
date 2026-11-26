# Kelvaroq mesh launch port (AMD engine)

Surgical port of the mesh-launch half of fablinoo/kelvaroq patch `0041-mesh-launch-wide-hash` onto `engine-amd` branch `feat/kelvaroq-mesh-launch-amd`. GPL-3.0-or-later, same terms as both trees. No game files. Wide hash was not copied. The NVIDIA `engine` tree was not edited.

Worktree: `d:\GTA 6 inD3X\vt-amd-mesh`, branched from `engine-amd` `main` `cf8d584` (`gpu: bind aligned constant views on the host copy (kelvaroq 0038)`).

Source: NVIDIA `engine` `8fca3a1` (`gpu: launch one mesh record from an amplification stage`) and `docs/_kelvaroq_mesh_port.md`. The amplification DXIL is that commit's `launch_code.rs` (dxc 10.0.26100.0).

## Landed

`c06fc60` — `gpu: launch one mesh record from an amplification stage`

- `crates/victory-gpu/src/launch.hlsl`, `launch.rs`, `launch_code.rs` — amplification shader (space 9, 4-byte payload), root parameters, `record`, embedded DXIL. `HostList::list` is a `Rec`, so the list-6 cast goes through its deref, as `draw` already does.
- `crates/victory-gpu/src/lib.rs` — `mod launch`.
- `crates/victory-gpu/src/draw.rs` — `DispatchMesh` goes through `launch::record` when the pipeline has a launch stage. One indirect mesh record (`max == 1`, no count buffer) returns before the hoist, the batch, and the window, and does not call `indirect::bound`. The record is read after `refresh` (this tree has no gather of argument bytes). Other mesh indirect calls bind `Launch::plain` after the existing clamp and keep that path. `drew` still runs, so an open batch and a light probe update as on any other mesh draw.
- `crates/victory-gpu/src/pipeline/host.rs` — `HostPipeline::launch`, root parameters appended only when the flag is on, mesh PSO stream carries an amplification subobject, library name `mesh payload` / `mesh launched`. Integer targets still lose blending (`host_blend`). Fallback: if the root signature or the launched PSO is refused, the pipeline is made without the stage. Test `mesh_records_are_launched_by_the_amplification_stage` (skips without mesh shaders or `dxc`).
- `crates/victory-gpu/src/host.rs` — `launch::line` from `late_line`, inside the `late()` guard, same place as the NVIDIA line.
- `crates/victory-shader/src/emit/shader.rs` — `MESH_PAYLOAD_BYTES = 4`, `LAUNCH_SPACE = 9`. Mesh entry metadata names those payload bytes.
- `crates/victory-shader/src/emit/mod.rs` — re-exports those two constants.
- `crates/victory-shader/src/emit/container.rs` — MSInfo bytes 8..12 are the payload size. Signature row order is unchanged.

## Flag

`VICTORY_MESH_LAUNCH=1` turns the stage on. Unset or any other value keeps today's `DispatchMesh` and the CPU clamp (`launch` is `None`, so `draw.rs` does not take the new path). Kelvaroq's own patch is on unless `=0`. This port stays off until `mesh_records_are_launched_by_the_amplification_stage` is green on a GPU. That test was not run here.

Mesh shaders still declare a 4-byte payload either way. A mesh shader that declares a payload is accepted without an amplification shader; one that declares none is refused when an amplification shader is present. The empty amplification subobject is in every mesh PSO stream, so pipeline-library keys change from `mesh triangles` to `mesh payload` even while the flag is off. A direct `DispatchMesh` still cuts the count at 65,535 on the CPU while the flag is off; with the stage on, the shader applies that limit.

## Not ported

- **Wide hash** (`card_hash_wide`, `CARD_COMPARE`, `card_compare_dispatch`). Not copied. The AMD card-hash path is unchanged.
- **`0043` window rename.**
- **`indirect.rs`.** The single-record path returns from `draw.rs` before `bound` / `bound_before` / batches / windows. No rewrite of the clamp.

## Compile

`CARGO_TARGET_DIR=C:\vt-amd`, from the worktree:

- `cargo check -p victory-gpu` — finished
- `cargo check -p victory-gpu --features diagnostics --tests` — finished (typecheck only; the GPU test was not executed)

No game run.

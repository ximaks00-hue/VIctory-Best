# Kelvaroq mesh launch port (NVIDIA engine)

Surgical port of the mesh-launch half of fablinoo/kelvaroq patch `0041-mesh-launch-wide-hash` onto `engine` branch `feat/kelvaroq-mesh-launch` (`8fca3a1`). GPL-3.0-or-later, same terms as both trees. No game files. Wide hash was not copied. `0043` (window rename) was not copied.

Base is current `main` at the time of the branch: `bbed590` (`gpu: default VICTORY_ASYNC_SUBMIT on unless =0`), one commit after `2e9012f`. `indirect.rs` was not edited. The CPU clamp stays for mesh calls the amplification stage does not take (a count buffer, or more than one record).

## Landed

- `crates/victory-gpu/src/launch.hlsl`, `launch.rs`, `launch_code.rs` — amplification shader (space 9, 4-byte payload), root parameters, `record`, embedded DXIL from kelvaroq (dxc 10.0.26100.0).
- `crates/victory-gpu/src/lib.rs` — `mod launch`.
- `crates/victory-gpu/src/draw.rs` — `DispatchMesh` goes through `launch::record` when the pipeline has a launch stage. One indirect mesh record (`max == 1`, no count buffer) is read on the card and does not call `indirect::bound`. Other mesh indirect calls bind `Launch::plain` (same root signature, no amplification stage) and keep the existing clamp / window path.
- `crates/victory-gpu/src/pipeline/host.rs` — `HostPipeline::launch`, root parameters appended only when the flag is on, mesh PSO stream carries an amplification subobject, library name `mesh payload` / `mesh launched`. Fallback: if the root signature or the launched PSO is refused, the pipeline is made without the stage. Test `mesh_records_are_launched_by_the_amplification_stage` (skips without mesh shaders or `dxc`).
- `crates/victory-gpu/src/host.rs` — `launch::line` from `late_line` only.
- `crates/victory-shader/src/emit/shader.rs` — `MESH_PAYLOAD_BYTES = 4`, `LAUNCH_SPACE = 9`. Mesh entry metadata names those payload bytes.
- `crates/victory-shader/src/emit/mod.rs` — re-exports those two constants.
- `crates/victory-shader/src/emit/container.rs` — MSInfo bytes 8..12 are the payload size. Signature row order is unchanged (not the kelvaroq sort).

## Flag

`VICTORY_MESH_LAUNCH=1` turns the stage on. Unset or any other value keeps today's `DispatchMesh` and the CPU clamp (`launch` is `None`, so `draw.rs` does not take the new path). Kelvaroq's own patch is on unless `=0`. This port stays off until `mesh_records_are_launched_by_the_amplification_stage` is green on a GPU. That test was not run here.

Mesh shaders still declare a 4-byte payload either way. Kelvaroq's note: a mesh shader that declares a payload is accepted without an amplification shader; one that declares none is refused when an amplification shader is present (`E_INVALIDARG` on an RTX 5080). The empty amplification subobject is in every mesh PSO stream, so pipeline-library keys change from `mesh triangles` to `mesh payload` even while the flag is off.

## Not ported

- **Wide hash** (`card_hash_wide`, `CARD_COMPARE`, `card_compare_dispatch`). Already present in `host.rs` with default off and a different hash than the one-thread compare. Left as-is. Plan: do not flip that default in this commit.
- **`0043` window rename.**
- **`indirect.rs`.** The single-record path returns from `draw.rs` before `bound` / windows. No rewrite of the clamp.

## Compile

`CARGO_TARGET_DIR=C:\vt-eng`, from the engine tree:

- `cargo check -p victory-gpu --features diagnostics` — finished
- `cargo check -p victory --features diagnostics` — finished
- `cargo check -p victory-gpu --features diagnostics --tests` — finished on this branch (typecheck only; the GPU test was not executed)

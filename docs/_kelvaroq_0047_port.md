# Kelvaroq 0047 cached compute and empty wave masks

Surgical port of the safe pieces of fablinoo/kelvaroq patch `0047-signature-order-lane-masks` onto both engines. GPL-3.0-or-later, same terms as both trees. No game files. Signature row order was not changed.

Work was done in worktrees:

- `d:\GTA 6 inD3X\vt-0047-engine`, branch `feat/kelvaroq-cached-compute`
- `d:\GTA 6 inD3X\vt-0047-amd`, branch `feat/kelvaroq-cached-compute`

The worktrees were created at `engine` `19de3f5` and `engine-amd` `19757cd`. The commits were then rebased onto the mains that had moved, so `19de3f5` and `19757cd` remain ancestors.

## Commits

| Tree | Branch | Parent | Commit |
| --- | --- | --- | --- |
| `engine` | `feat/kelvaroq-cached-compute` | `7a8681c` fill-ahead (kelvaroq 0038); ancestor `19de3f5` | `972658653de165c07304299f6259bd5809b40dc1` |
| `engine-amd` | `feat/kelvaroq-cached-compute` | `bec7754` null-fence wait; ancestor `19757cd` | `d209c07d8f489e1a3d37cddc94d4a1c3ce5f3065` |

## Landed

### Slot `0x218` (`cached_compute`)

Device slot `0x218` is `pipeline::cached_compute`. A miss writes null to the out pointer, counts the miss, and returns `E_NOTIMPL`. The title retries slot `0x1f0` (`create_compute_x`) with the full shader container. Slot `0x1c8` stays the unknown pipeline and still logs the first samples, now as a single method.

`pipeline::tests::cached_compute_miss_falls_back_to_the_compute_container` calls `0x218`, checks the null out and the failure code, then creates the same compute container through `0x1f0`.

### `VICTORY_WAVE_ZERO_MASK`

Default on unless the variable is `0`. In `emit/lower.rs`:

- An identically empty mask (`Bool::FALSE`) is the integer 0 in both dwords, including inside a lane branch, so it does not ballot or exchange.
- A scalar `s_mov_b64`, or `s_and_b64` / `s_or_b64` of a register with itself, whose source was written in the entry block, is read as that entry mask. Both host waves can ballot it before the branch.
- `VICTORY_WAVE_OWN_BITS` is unchanged.

`empty_and_copied_wave_masks_can_be_read_in_a_lane_branch` covers the off switch (still `a lane mask exchanged where not every lane runs`), a dynamic `s_and_b64` with a literal (still that refusal), an empty `s_xor_b64 exec, exec`, and a copy of `exec`.

Those tests passed beside the existing `needs_every_lane` / own-bits tests and, on NVIDIA, `signature_keeps_the_console_element_order_within_a_row` and `reconcile_row_interp_matches_constant_and_used_siblings`.

## Not ported

- `container.rs` signature sort. NVIDIA keeps the console element order (VItoriaBr). AMD already sorts by register, then name offset; that file was not edited.
- `pipeline/host.rs` `wave_lanes` logging and the host wave-width pipeline test.
- The `emit/mod.rs` diagnostics line that prints a refused compute wave operation.

## Check

`cargo check -p victory-shader -p victory-gpu --offline` finished for both trees.

- NVIDIA: `CARGO_TARGET_DIR=C:\vt-eng` from `d:\GTA 6 inD3X\vt-0047-engine`
- AMD: `CARGO_TARGET_DIR=C:\vt-amd` from `d:\GTA 6 inD3X\vt-0047-amd`

`cargo test -p victory-shader --lib --offline` on NVIDIA: 223 passed, 3 ignored, including the new mask test, own-bits, `reconcile_row_interp`, and the console signature-order test. After the rebase onto `7a8681c`, `empty_and_copied_wave_masks_can_be_read_in_a_lane_branch` and `cached_compute_miss_falls_back_to_the_compute_container` passed again.

On AMD, the wave / container / own-bits / signature / mask filter: 57 passed, including the new mask test and `packed_vertex_outputs_preserve_name_order_and_declared_interpolation`. After the rebase onto `bec7754`, the new mask test and `cached_compute_miss_falls_back_to_the_compute_container` passed again. A full AMD lib run was stopped while unrelated VALU GPU tests were still going; it had not reported a failure.

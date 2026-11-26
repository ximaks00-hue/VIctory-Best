# Marvisak POPS collision id seed (AMD)

Surgical port of Marvisak-VIctory `7ac1f54` (*Shaders: seed POPS collision id with wave_id != collision_id*, #2395). GPL-3.0-or-later, same terms as the AMD tree. No game files.

**Credit:** Marvisak-VIctory (`d:\GTA 6 inD3X\Marvisak-VIctory`), `crates/victory-shader/src/emit/lower.rs` and `synthetic_tests.rs`.

## NVIDIA

No AMD-style path, and no donor path either. `engine` `77d8bd6` has no ordered-section tracker and no collision-id seed (`pops_collision` / `ordered_section` are absent). `src_pops_exiting_wave_id` is only a disassembly name. Nothing to land.

## AMD

Worktree `d:\GTA 6 inD3X\vt-pops-amd`, branch `feat/marvisak-pops-collision`, base `engine-amd` `b10d721`. Landed as `007a327d75960df4a5c47675678e5e1cad30a5b7`.

Best does not key the seed the way the donor does (`self.pops` when `db_shader_control` bit 16 is set, and pixel `initialized_sgprs == n + 1`). Pixel `io.initialized_sgprs` stays `None`. The collision SGPR is the one `pops_collision` already recognises: an ordered section (`s_setreg_b32` of `HW_REG_POPS_PACKER`) whose input SGPR is only taken apart with `s_bfe_u32` / `s_lshr_b32`, including the packer field at bits 28..29. That value was `0`, so wave id and collision id were both 0. `wave_id + ~collision_id` is then `0xffff_ffff`, and `s_cmp_lt_u32` never holds. Active lanes skip the wait when the overlap bit is clear; an inactive lane (EXEC clear at `s_cbranch_vccnz`) falls through and spins until the pixel loop limit.

The seed is now `1 << 16` (overlap clear, wave id 1, collision id 0), so that sum is 0. `src_pops_exiting_wave_id` is already 0 inside an ordered section, and the first compare exits. Rasterizer-ordered views still order the accesses.

Best has no `synthetic_tests.rs`. The donor WARP draw is `pops_wait_loop_exits_immediately_for_inactive_lanes` in `emit/mod.rs`. It is wave32 (the donor is wave64) and adds the packer extract plus `s_setreg_b32` so `pops_collision` names `s1`. `s_setreg_b32` is still not modelled; it has no writes, so lowering keeps going and the ordered section is recorded. Pixel loops are cut at 128 (`1 << 7`), not the donor's uncut `1 << 20`.

## Test

`CARGO_TARGET_DIR=C:\vt-amd`, from `vt-pops-amd`:

```text
cargo test -p victory-shader --lib --locked -- pops_wait_loop_exits_immediately_for_inactive_lanes an_ordered_section_uses_rasterizer_ordered_views
```

Both passed (WARP draw: pixels `x < 2` export 0, the others export 1). The existing ordered-section ROV test still passes with the new seed.

No game run.

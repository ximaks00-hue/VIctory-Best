# Marvisak kill_exit — both engines

**Ported.** No commit, no push. Donor Marvisak-VIctory `4a53da7` (*Shaders: a loop that leaves to a no-output end is no discard*, #2306), GPL-3.0-or-later. Credit: Marvisak-VIctory (`d:\GTA 6 inD3X\Marvisak-VIctory`).

Checked against NVIDIA `engine` `dcc650d` and AMD `engine-amd` `5f9a2c3`, then edited in place.

## What Best already did

Both trees had `LaneExit`, `exits`, and `guards`, and no `Structured::discards`. A loop that leaves through `s_andn2 X, X, exec` and its SCC to a null `done` export was already a normal branch: nothing forced that back edge to `Bool::TRUE`. The bug #2306 fixes is the donor treating that end as a pixel discard, so every lane stayed in the loop until the iteration limit.

A forward branch on the same test to a null export was not a recorded discard. Those lanes took the kill exit. The donor keeps them in the live mask as helpers and emits `discard` at the `s_andn2`.

## What landed

`Lanes::discards` / `Lanes::kill_exit` / `Lanes::kills`, `Structured::discards`, and `structure::killing` (helpers off: the console removes the lanes). `kills` is filled once in `Lanes::new` and kept across `reset`. A kill keeps the old mask and forces the branch so no lane takes the null-export exit. An `s_mov` of EXEC from a saved mask other than that live mask is not a kill, which is the loop case.

Emit reads the map: `Lower::run` emits `discard` at that instruction, and `emit_program` retries with `killing` when lowering fails and `discards` is not empty. `structure_wide` still keeps helpers. `fill_phis`, `Lower::dead`, and `VICTORY_STRICT_JOINS` are unchanged. `dead_on_edge` was not added.

## konst (`120233c`) — blocked

`120233c` (*ignore guarded or modified v_mov_b32 in Lower::konst*, #2448) returns `None` from `Lower::konst` when `guards[b][i]` is set, and it only folds `v_mov_b32` with no SDWA, DPP, abs, neg, clamp, or omod. That function feeds `dead_on_edge` / `compared`. Both Best trees have no `konst`, `konst_operand`, or `dead_on_edge`. The `v_mov_b32` arms in `lower.rs` classify wave values and lower the instruction; they do not constant-fold a phi edge. Ignoring a guarded move there would not implement the donor test, and copying `konst` would pull in the `dead_on_edge` walk. Not ported.

## Verify

`cargo check -p victory-shader --message-format=short` finished clean on both trees.

`cargo test -p victory-shader --lib -- structure::tests`: NVIDIA 14 passed, AMD 15 passed, including `a_loop_exit_to_a_null_export_is_no_discard` (discards empty, back edge not `Bool::TRUE`) and `a_forward_exit_to_a_null_export_is_a_discard` (one discard).

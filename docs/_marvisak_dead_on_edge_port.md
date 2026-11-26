# Marvisak dead_on_edge — both engines

**Skipped.** No commits. Worktrees `d:\GTA 6 inD3X\vt-dead-eng` and `d:\GTA 6 inD3X\vt-dead-amd` were not created. Branches `feat/marvisak-dead-on-edge` were not created.

Donor: Marvisak-VIctory `366a978` (*Shaders: guarded scalar writes kill stale SGPRs in dead_on_edge*, #2468), GPL-3.0-or-later. Credit: Marvisak-VIctory (`d:\GTA 6 inD3X\Marvisak-VIctory`), `crates/victory-shader/src/emit/lower.rs`.

Checked against NVIDIA `engine` `main` `b05f845` and AMD `engine-amd` `main` `b10d721`. Neither tree contains `dead_on_edge`. The six-line change does not compile on either file, and wiring it in would replace Best's join filling. No half-port.

`366a978` does not call `kill_exit`. That symbol is a separate absence (`4a53da7`, `Structured::discards`). Both Best `structure.rs` files already have `LaneExit`, `exits`, `guards`, and `Bools::meet`. The structurizer output is not what blocks this delta. The blocker is the consumer in `emit/lower.rs`.

## What the donor changes

Before `366a978`, `Lower::dead_on_edge` removed a register from the stale set only when the writing instruction had no lane guard (`else if guard.is_none()`). A VGPR write under EXEC must keep the old value for inactive lanes. An SGPR or SCC write does not: `v_readfirstlane_b32` and `v_cmp_*` overwrite the scalar even when EXEC is narrowed and there is no branch.

The patch kills every write when `guard` is `None`, and under a guard kills only writes that are not `Reg::V`. The new test `a_guarded_scalar_write_kills_a_stale_sgpr` is the timestamp in `s6` (`s_memtime`), a VGPR flag that skips that read on `s0 == 0`, then a `v_cmpx` that narrows EXEC and a guarded `v_readfirstlane_b32` into `s6` before `s6` is read again. `lowers` must succeed. Replacing that read-first with `s_nop`, or setting the flag on both paths so the earlier read sees the timestamp, must fail.

That walk was not added by `366a978`. `fn dead_on_edge` comes from Marvisak `0b35b7f`. The call in `fill_phis` is:

```text
read = live_edges contains (phi.value, predecessor index)   // a7fc47a
missing value becomes 0 when read && (never_taken(q, b) || dead_on_edge(b, n, phi.reg))
```

`dead_on_edge` follows the register along the lane's branches. Phi constants come from `konst` / `konst_operand`. A guard or branch that depends on the stale value is `touches`. Constant compares are `can_be` / `compared`. `LaneExit` chooses the next block. Scalar SOP arithmetic taints the result; any other read returns "not dead". Paths that agree on which registers still hold the value are merged. The visit cap is `4 * blocks + 64`.

`120233c` later changes `konst` so a guarded or modified `v_mov_b32` is not a constant. Best has neither `konst` nor that follow-up.

## What Best has instead

Both engines fill data phis in `Lower::fill_phis` and answer "is this incoming value dead?" with `Lower::dead`. NVIDIA `dead` is about line 5028 and `fill_phis` about line 11500. AMD `dead` is about line 6104 and `fill_phis` about line 13333. The two bodies match on this path.

`dead(v)` is true when `v` is in `stale` (a descriptor dword with no host number, or a non-console lane-mask dword), or when `v` is a phi and every argument is dead. It does not walk instructions, guards, or later overwrites. A guarded `v_readfirstlane_b32` never removes an SGPR from that set.

`fill_phis` substitutes `i32 0` only when the phi is a join of numbers (not SCC, not itself a mask) and `dead(arg)` is true. A phi that something reads (`read_phis`) and whose argument is still missing retries with the missing-value reason, or "a join of mismatched values". Phis that are read only by other phis enter `read_phis` only when `VICTORY_STRICT_JOINS` is set. The comment on both trees says about 40 programs stop if that is always on. Best-only arms on the same match are the console mask dword, `scc_some` (per-lane SCC join forces a retry), lazy barycentrics, and a root parameter loaded at the join.

`v_readfirstlane_b32` on both trees lowers the scalar result with `write(..., None)` inside `valu`. That is the DXIL value of the instruction. It is not a liveness kill of an earlier phi edge. The other `guard.is_none()` sites are the float cache in `write_f` and the first-lane half-wave exchange. Neither is `dead_on_edge`.

Search of both `victory-shader` trees: no `dead_on_edge`, `live_edges`, `never_taken`, `lane_edge`, `konst`, `can_be`, `compared`, or `touches`. No `kill_exit` and no `Structured::discards`.

Both trees already contain the older timestamp test `a_missing_value_stays_missing_through_two_live_joins` (`s_memtime` into `s6`, two scalar overwrites, `group_ids_xy = 3 << 7`). It is `#[ignore]` because strict joins are off. They do not contain `a_guarded_scalar_write_kills_a_stale_sgpr`.

## Remaining gap

To land #2468, both engines need the register walk and the phi-edge contract it plugs into, not a local edit of `dead`:

1. `dead_on_edge`, `touches`, `can_be`, `konst`, `konst_operand`, `compared` (the `366a978` kill is the `regs.remove` arm of that walk).
2. `live_edges` and `never_taken` (and `lane_edge`), then the `fill_phis` arm that zeros a missing value only when that edge is live and the register is dead along it.
3. A decision for the Best arms that arm would sit beside: `VICTORY_STRICT_JOINS`, `dead()` descriptor zeros, `scc_some`, mask dwords, barycentrics, root user-data. Replacing `fill_phis` with the donor body drops those. Adding `dead_on_edge` as an extra zero without `live_edges` zeros edges Best currently retries, which is the strict-joins set the ignore comment is protecting.

Until that contract exists, the donor test cannot be copied. With strict joins off, Best can accept the stale-`s6` shader by treating the phi as unread and supplying zero. The test's `s_nop` case would then pass `lowers` and the assertion would be wrong. Forcing every missing SGPR to zero so the positive case passes would hide the timestamp on the two negative cases and on the ignored two-join test.

No `cargo test` was run. There is no `dead_on_edge` to compile. `CARGO_TARGET_DIR` was not used.

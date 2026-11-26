# cool_fox NVIDIA stability port (engine)

Surgical port of analysis ranks 1–2 from codec-d/cool_fox onto the NVIDIA engine. GPL-3.0-or-later, same terms as both trees. No game files.

Source: `d:\GTA 6 inD3X\cool_fox` HEAD `f4b48ad` (*Publish the pareto-residency Windows build and portable launcher*). The DoubleGhosty mirror is a single-commit snapshot of that tree ([DoubleGhosty/cool_fox](https://github.com/DoubleGhosty/cool_fox.git)). Upstream product is codec-d/cool_fox. The bug those two fixes close is in `cool_fox/docs/bug-journal.md` (2026-11-25, 21:30–22:28): Wave32 transmission/eye shaders, and NVIDIA’s 262144 dynamic descriptor slots.

Worktree `d:\GTA 6 inD3X\vt-coolfox-engine`, branch `feat/coolfox-nvidia-stability`, off engine `main` `9726586`.

## Commit

| Tree | Branch | Base | Commit |
| --- | --- | --- | --- |
| `engine` | `feat/coolfox-nvidia-stability` | `9726586` gpu/shader: cached_compute slot 0x218 and WAVE_ZERO_MASK | `6726fb8cef3cab4e10cefb5a3f43b52a49ae784b` |

## Landed

### 1. Wave32 guard at a join (`victory-shader`)

`crates/victory-shader/src/resource.rs`. `Tracer::at` is the instruction site, not the block. `descriptor` and `live` put that instruction’s `lanes.guards[block][inst]` into the lane facts used while `only_edge` drops dead join predecessors.

Without the guard, a lane that took `s_cbranch_execz` into the join (EXEC clear, sampler never written) was still a possible edge. The tracer then refused the access, and Wave32 `without_early_outs` dropped `CS_AlphTransmissionPrefilterMip`. Transmission, eye, and dual-source blend shaders drew black squares. The guarded `image_sample_lz` only runs on the arm that built the immediate sampler, so that arm is the only edge.

Test: `a_guarded_access_excludes_dead_lane_edges_at_a_join`.

`made_raw` in cool_fox’s `descriptor` was left out. It is a separate raw-view rewrite, not the guard fix.

### 2. Dynamic descriptor slots on completion (`victory-gpu`)

`Detached::release_tables` in `crates/victory-gpu/src/list.rs` calls `State::tables_done` on the detached draw state.

Called when the card has finished the flight, before the lists are parked for recycle:

- `Host::relay_land`
- `Host::settle`

Until then, `Detached` kept those slots until `land` recycled the list. cool_fox held the last `bury_lag` flights (16 on a limited-RAM host, 64 otherwise) and the 262k NVIDIA pool ran out, dropping draws. `tables_done` is idempotent: a later `Drop` of an already-released state does not free the slots twice.

## Not ported

- **`bury_lag` recycle delay.** cool_fox `land()` only recycles `landed.len() - bury_lag()` lists, and `bury_lag()`’s default calls `residency::limited_host_ram()`. This engine has no `bury_lag` and `land()` still recycles every landed flight. Slots are released at GPU completion anyway, so they are not pinned across that delay. The delay itself is residency-adjacent page-fault mitigation and was not copied.
- **Always-on residency** (`residency.rs`, pool/texture admission). Rank 4. Not this task.
- **Synchronous bake upload** (`BAKE_UPLOAD`, `execute_sync_internal`, `flush_for_bake`). Rank 5. Not this task.
- **d16 `SLOT_TABLE_STRIDES` / `heap_strides`.** Rank 3. Not this task.
- **`settle_for_fence` retry in `draw.rs` and inverted `VICTORY_INDIRECT_REST`.** Same journal paragraph as the slot fix, different bugs. Not ranks 1–2.

## Check

From `d:\GTA 6 inD3X\vt-coolfox-engine`, `CARGO_TARGET_DIR=C:\vt-eng`:

- `cargo check -p victory-shader -p victory-gpu` — finished, dev profile
- `cargo test -p victory-shader --lib` — 224 passed, 0 failed, 3 ignored, including `a_guarded_access_excludes_dead_lane_edges_at_a_join` and the existing join/waterfall tests

The GPU was not run. No game files were copied.

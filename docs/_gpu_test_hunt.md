# victory-gpu lib test hunt (no game)

Hunt date: 2026-11-26. Command (both trees):

```text
CARGO_TARGET_DIR=C:\vt-eng   # or C:\vt-amd
cargo test -p victory-gpu --lib --offline -- --test-threads=8
```

Source trees: `VIctory-Best/engine` @ `d53c03c`, `VIctory-Best/engine-amd` @ `349b897`.

## Summary matrix

| Tree | HEAD | Compile | Result | ran | passed | failed | ignored | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **engine** (NVIDIA) | `d53c03c` | OK (~33s) | **PASS** | 243 | 236 | 0 | 7 | Full green |
| **engine-amd** (AMD) | `349b897` | OK (~48s) | **FAIL** | 426 | 388 | **3** | 35 | Indirect clamp/budget on WARP + host list |

No fixes applied in the hunt itself. Follow-up: `engine-amd` worktree `vt-amd-indirect` branch `feat/amd-indirect-tests` (note `docs/_amd_indirect_fix.md`).

Production budget/charge logic is unchanged. `409775f` made take-the-rest opt-in (`VICTORY_INDIRECT_REST=1`, default off) so one oversized record does not empty later draws (codec-d/cool_fox `f4b48ad`). NVIDIA `d53c03c` still always takes the rest; that is intentional on that tree and is why its copies of the first two tests pass. The three AMD failures were expectations from before the default flip:

1. Lane-order called `four_records_of_a_group(true)` but `make_from` defines `REST` as 0, so record 2 kept 50 (take-nothing). The helper now forces `true ?` / `false ?`.
2. Three 65,535×16 dispatches leave 2,048 threads; the third does not fit and does not spend them, so the next 64-thread dispatch still runs (hits 1). The fixture now adds a 32-group record so the three sum to exactly 2^27.
3. `warp_batch_charges_every_execution` is AMD-only. Three executions of a 2^26 draw are one job over the budget; take-nothing spends 0, not 2^27. The assertion now counts only charges that fit.

## AMD failures (actionable bugs / regressions)

| Test | File | Assertion | Likely area |
| --- | --- | --- | --- |
| `indirect::tests::host_list_budget_starts_empty_at_each_submission` | `indirect.rs:2867` | `hits == 0`, got `1` round 0 | Per-submission indirect budget zeroing on host execute/reset |
| `indirect::tests::warp_a_group_charges_its_records_in_lane_order` | `indirect.rs:2709` | record 2 clamped to `[0,0,7,9]`, got `[50,1,7,9]` | `VICTORY_INDIRECT_REST` / group lane charging on WARP |
| `indirect::tests::warp_batch_charges_every_execution` | `indirect.rs:3318` | `spent == min(BUDGET, …)`, got `0` vs `134217728` | Batched indirect clamp spend accounting (AMD-only test) |

NVIDIA **engine** runs `host_list_budget_starts_empty_at_each_submission` and `warp_a_group_charges_its_records_in_lane_order` successfully; it has **no** `warp_batch_charges_every_execution` (AMD-only).

## Recent-path test coverage

Ports / switches touched in bake, show-after, FSR, Marvisak work:

| Path / switch | Primary files | Unit tests exercising it | engine | engine-amd |
| --- | --- | --- | --- | --- |
| **Bake upload / sync** | `draw.rs`, `descriptor/host.rs` | `draw::tests::a_bake_draw_names_the_indices_of_its_constants_and_records` | pass | **no test** |
| **Bake residency** | `residency.rs` | `residency::tests::bake_and_lookahead_leave_room_for_live_game_allocations` | pass | pass |
| **Show-after** (`VICTORY_SHOW_AFTER`) | `descriptor/host.rs`, `draw.rs`, `heap_worker.rs`, `host.rs` | No dedicated test; tiles use `show_from` | — | `tiles::tests::show_from_clamps_2d_and_2d_array_and_adjusts_min_lod` pass |
| **Show-after (NVIDIA tiles)** | `tiles.rs` | `tiles::tests::show_from_preserves_resource_min_lod_for_2d_and_2d_array` | pass | N/A (different test name/behavior) |
| **Marvisak GPU (#2301/#2449/#2462)** | `pipeline.rs`, `descriptor.rs`, `descriptor/host.rs` | `a_stream_of_any_alignment_is_read`, `null_cbv_clears_a_stale_view`, typed-UAV guard (compile) | pass | pass |
| **FSR / FidelityFX HLE** | `victory-hle::fidelityfx` (not `victory-gpu --lib`) | `cargo test -p victory-hle --lib fidelityfx` per `_dexnom_fsr_port.md` | not run here | not run here |
| **Indirect batch/clamp (Kelvaroq-style)** | `indirect.rs` | See failure table | pass (subset) | **3 fail** |

## TODO / FIXME / `unimplemented!` grep (recent victory-gpu)

| Pattern | engine `crates/victory-gpu` | engine-amd `crates/victory-gpu` |
| --- | --- | --- |
| `TODO` / `FIXME` / `unimplemented!` / `todo!` | **none** | **none** (only local name `todo` in `replay/snap.rs` MPSC channel — not a marker) |

Related HLE: `victory-hle/.../display.rs` comment references `TODO.md` (doc only, not `unimplemented!`).

No stub handlers found in bake / show-after / descriptor hot paths on either tree.

## Ignored tests (by theme)

| Theme | engine (7) | engine-amd (extra / total 35) |
| --- | --- | --- |
| GPU / WARP hardware | `rebar_copy_bytes…`, `two_dirty_card_buffers…`, `tiles::levels_on_demand_on_the_card` | same + more card-step / upcheck / refresh suites |
| Benchmark / measurement | `texture_checks_per_submission`, `indirect::bare_cost`, `indirect::bench_indirect_draw_barriers` | + `host::torn::hash_costs`, `texture::allocation_costs::*`, `draw::heap_range_tests::spans_of_a_pass` |
| Env-isolated relay | — | `host::card_steps::*`, `host::upcheck::*`, `host::refresh_tests::*` (need `VICTORY_RELAY` / separate process) |
| OS / diagnostics | `drvwatch` event-log write | — |

Ignored tests are intentional; not counted as hunt failures.

## Module smoke (both trees, all passed unless noted)

| Module cluster | engine | engine-amd |
| --- | --- | --- |
| `descriptor::host::*` | pass | pass |
| `shadow::*` | pass | pass |
| `watch::*` | pass | pass |
| `pipeline::*` (incl. depth_bounds, Marvisak stream) | pass | pass |
| `plaincopy::*` | pass | pass |
| `queue2::*` | pass | pass |
| `indirect::*` | pass | **3 fail** (see above) |

## Follow-ups (document only)

1. **AMD indirect budget**: reconcile `host_list_budget_starts_empty_at_each_submission` with NVIDIA behavior before relying on per-submission clamp resets in game.
2. **AMD-only batch test**: `warp_batch_charges_every_execution` — verify clamp shader / budget buffer init on WARP vs hardware.
3. **Bake test parity**: port or add `a_bake_draw_names_the_indices_of_its_constants_and_records` on `engine-amd` if bake-upload ports keep diverging.
4. **FSR**: keep HLE `fidelityfx` tests in a separate matrix (`_dexnom_fsr_port.md`); not part of `victory-gpu --lib`.

## Credit / port docs

- Show-after: `_show_after_nvidia_port.md`, `_ambient_show_after_port.md`
- Bake: `_coolfox_bake_port.md`, `_amd_bake_settle_port.md`
- FSR: `_dexnom_fsr_port.md`
- Marvisak GPU: `_marvisak_gpu_fixes_port.md`
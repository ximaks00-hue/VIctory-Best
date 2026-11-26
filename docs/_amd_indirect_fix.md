# AMD indirect budget tests (REST default)

Worktree `d:\GTA 6 inD3X\vt-amd-indirect`, branch `feat/amd-indirect-tests`, base `engine-amd` `349b897`.

## Which semantics

NVIDIA Best (`engine` `d53c03c`) always takes the rest of a list's budget when one record does not fit, so later records in that list run empty. That shader has no switch. Those tests pass there.

AMD production does not. `409775f` (`gpu: default VICTORY_INDIRECT_REST off unless =1`) matches codec-d/cool_fox `f4b48ad`: one oversized record takes nothing, and a later record that still fits runs. Opt in with `VICTORY_INDIRECT_REST=1`. The clamp and the batched clamp already implement that. No production budget or charge change in this fix.

The three `victory-gpu` lib failures on AMD were tests still written for take-the-rest.

## What was stale

| Test | What it saw | Why |
| --- | --- | --- |
| `warp_a_group_charges_its_records_in_lane_order` | record 2 `[50,1,7,9]` | `four_records_of_a_group(true)` left `REST ?` in the source. `make_from` now defines `REST` as 0, so the "on" path was the default. Record 2 is the take-nothing result. |
| `host_list_budget_starts_empty_at_each_submission` | hits 1, wanted 0 | Three dispatches of 65,535×16 groups cost 67,107,840 each. Two leave 2,048. The third does not fit and, with take-the-rest off, does not spend those 2,048. The following 1×1×1 (64 threads) still runs. |
| `warp_batch_charges_every_execution` | spent 0, wanted 134,217,728 | One job charged three times costs `3 * 2^26`, which is over the budget. Take-nothing spends 0 and the record is empty. The old expectation saturated to the cap (`1<<27`). |

## Test updates

- Lane-order helper replaces `REST ?` with `true ?` or `false ?`, so the opt-in path and the default path are both compiled on purpose.
- Host-list fixture is two 65,535×16 dispatches plus one of 32 groups: 67,107,840 + 67,107,840 + 2,048 = 2^27 exactly. The small record after them is empty, and the next submission still starts at 0. That is the reset the test is named for, without depending on take-the-rest.
- Batch charge expectation walks the jobs in order and adds a cost only when it fits. Three executions of 2^26 expect spent 0. The batched shader under test is compiled with the take-the-rest arm forced off.

## Check

```text
CARGO_TARGET_DIR=C:\vt-amd
cargo test -p victory-gpu --lib --offline -- --test-threads=8 host_list_budget_starts_empty_at_each_submission warp_a_group_charges_its_records_in_lane_order warp_batch_charges_every_execution
```

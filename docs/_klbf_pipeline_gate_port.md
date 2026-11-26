# klbf-lab `VICTORY_PIPELINE_GATE_S` (engine-amd)

Surgical port of PastiiJay/klbf-lab loading wait budget. GPL-3.0-or-later. Credit: **PastiiJay/klbf-lab** (myokex/victory-amd lineage in their README).

## Landed

`engine-amd/crates/victory-gpu/src/pipeline/make.rs`:
- `Pending::computes`
- `LOADING_FRAME` (4 s) / `LOADING_FRAME_COMPUTE` (12 s)
- `loading_left` from `VICTORY_PIPELINE_GATE_S` (default **120** s; `0` disables raise)
- Non-screen waits: `base.max(raised.min(remaining_gate))`; time past `PIPELINE_WAIT_MS` counts toward the gate
- Screen passes unchanged (`SCREEN_WAIT_MS`)

## Env

| Var | Default | Effect |
|---|---|---|
| `VICTORY_PIPELINE_GATE_S` | 120 | Total seconds of elevated loading waits; `0` = no raise |

## Prebuild note

klbf `apps/victory/src/prebuild.rs` + `library::crashed` **not** copied. Best already has:
- `victory warm` (process isolation + `warm-bad.txt`)
- Belobug `COMPILER_GUARD` VEH in `make.rs`

Those cover amdxc64 death better than in-process resume. Revisit only if warm gaps show up in playtest.

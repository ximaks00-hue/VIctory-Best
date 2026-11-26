# cool_fox RT pipeline gating port (rank 8)

Surgical port of analysis rank 8: `VICTORY_ACTIVATE_RAYS` and `VICTORY_RT_RESOLVE` in `victory-gpu/src/pipeline/make.rs`, from cool_fox onto both NVIDIA `engine` and AMD `engine-amd`. GPL-3.0-or-later. No game files.

Source logic: `d:\GTA 6 inD3X\cool_fox\crates\victory-gpu\src\pipeline\make.rs` (`left_out`, `named`, env gating on `CS_RaytracingResolve` and `CS_ScreenProbes_ActivateRays`).

## Worktrees

| Tree | Path | Branch | Base `main` |
| --- | --- | --- | --- |
| NVIDIA | `d:\GTA 6 inD3X\vt-rt-gates-eng` | `feat/coolfox-rt-gates` | `6726fb8cef3cab4e10cefb5a3f43b52a49ae784b` |
| AMD | `d:\GTA 6 inD3X\vt-rt-gates-amd` | `feat/coolfox-rt-gates` | `409775fb7fc870ecf2f1708d9a2d5fd919b1fc33` |

## Commits

| Tree | Commit |
| --- | --- |
| `engine` | `55eb1b2ef07b29d72566f1427c78c9497c0fc978` |
| `engine-amd` | `4bf9be47249921cb4c52d6a7c866020e32686c48` |

## Behavior (matches cool_fox)

- **`VICTORY_RT_RESOLVE`:** Default skips compiling `CS_RaytracingResolve` pipelines (left out of the make queue). Set `=1` to allow. When `VICTORY_BVH_BUILDER=1`, resolve is not skipped by default.
- **`VICTORY_ACTIVATE_RAYS`:** Default skips `CS_ScreenProbes_ActivateRays`. Set `=1` to allow. With `VICTORY_BVH_BUILDER=1`, activation runs unless explicitly `=0`.

Skipped pipelines set `Pending::left_out`; `ready`, `now`, and `early` return without queueing or making the host pipeline.

## Structure note

NVIDIA `make.rs` lacks cool_fox’s `scene_input` / screen-first extras; only the RT gate block was added. AMD `make.rs` already had screen/slow queues; same gate block. Both trees kept their existing pipeline worker layout.

## Check

From each worktree (`CARGO_TARGET_DIR=C:\vt-eng` or `C:\vt-amd`):

- `cargo check -p victory-gpu` — finished, dev profile (both worktrees).

No GPU run. Switches are compile-queue hygiene / diagnostics unless ray tracing is explicitly enabled.
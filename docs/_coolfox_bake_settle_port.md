# cool_fox residual bake settle (NVIDIA engine)

Surgical port of codec-d/cool_fox `flush_for_bake` settle retries onto the NVIDIA bake path that already landed in `a9a056c`. Credit **codec-d/cool_fox**.

Worktree `d:\GTA 6 inD3X\vt-bake-settle`, branch `feat/coolfox-bake-settle`, base `engine` `main` `ac2ba2b`.

Source: `cool_fox\crates\victory-gpu\src\draw.rs` `flush_for_bake` (~2159, up to four `needs_gpu_settle_for_bake` passes) and the empty-list publish arm of `early_textures` (~2368).

## Commit

| Piece | Commit | Result |
| --- | --- | --- |
| 4-pass bake settle + empty-list publish fence | `d53c03cf1c382187c5de1ee97857cc2896a71ea3` | landed |

## What changed

Gate is unchanged: `VICTORY_BAKE_UPLOAD` (`bake_upload()`). The list, the worker handoff, `promote_pending_flips`, and `publish_uploaded_slot` are the same path as `a9a056c`.

`crates/victory-gpu/src/descriptor/host.rs`

- `HostHeap::needs_gpu_settle_for_bake` — true when this heap still has an open-list show-after hold, or `bake_flips_in_flight` (submitted flip with `after > finished` and `after != u64::MAX`).

`crates/victory-gpu/src/draw.rs` `synchronous_bake_uploads`

- Before the worker lists are taken: up to four passes of settle, `texture_views_remade`, and `texture_slots_flip`. The loop stops when a pass did not need a settle, or the predicate is clear after the flip. `a9a056c` did this once and only for `bake_flips_in_flight`.
- If the bake list recorded nothing but `sync.publish` is not empty: `settle_for_fence` before `publish_uploaded_slot`. Copies that already sat on an earlier list are waited out. A list that recorded work still waits inside `execute_sync_internal`, then resets, then publishes.

## Not copied

- cool_fox `RESHOWN_AFTER` / `levels_changed_after`. NVIDIA keeps level remakes on `RESHOWN` and `VICTORY_VIEWS_REMADE_QUIET`. Adding that queue would change when view slots are rewritten, outside this settle retry.
- Worker publishes still stamped `after == u64::MAX`. Those lists are executed by this function after the loop (`take_ready_for_bake`). cool_fox has no such sentinel; folding them into the predicate would settle before the bake runs them.
- No rewrite of `BAKE_UPLOAD`, the dedicated list, or the title-list fallback when `new_list` fails.

## Check

From the worktree:

```text
CARGO_TARGET_DIR=C:\vt-eng cargo check -p victory-gpu
```

Finished `dev` profile successfully (2026-11-26). No game run.

## AMD engine

| Piece | Commit | Result |
| --- | --- | --- |
| 4-pass bake settle + empty-list publish fence | `349b8971f0479ec2d2835421b8f6a67e6a67282a` | landed |

Worktree `d:\GTA 6 inD3X\vt-amd-bake-settle`, branch `feat/amd-bake-settle`, base `engine-amd` `main` `200db41`. Same codec-d/cool_fox settle as NVIDIA `d53c03c`, on the draw/descriptor host bake path that already has `VICTORY_BAKE_UPLOAD` (`a856d96`). Credit **codec-d/cool_fox**. No rewrite of `BAKE_UPLOAD`.

`HostHeap::needs_gpu_settle_for_bake` and the four-pass pre-bake loop plus empty-list `settle_for_fence` before `publish_uploaded_slot` in `synchronous_bake_uploads` match the NVIDIA slice.

Check:

```text
CARGO_TARGET_DIR=C:\vt-amd cargo check -p victory-gpu
```

Finished `dev` profile successfully (2026-11-26). No game run.

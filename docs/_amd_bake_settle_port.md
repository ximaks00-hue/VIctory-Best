# cool_fox residual bake settle (AMD engine)

Surgical port of codec-d/cool_fox `flush_for_bake` settle retries onto the AMD bake path that already landed in `a856d96`. Credit **codec-d/cool_fox**.

Worktree `d:\GTA 6 inD3X\vt-amd-bake-settle`, branch `feat/amd-bake-settle`, base `engine-amd` `main` `200db41`.

Mirror of NVIDIA engine `d53c03c` on `synchronous_bake_uploads` / `HostHeap::needs_gpu_settle_for_bake`. `VICTORY_BAKE_UPLOAD` list and worker handoff are unchanged.

## Check

```text
CARGO_TARGET_DIR=C:\vt-amd cargo check -p victory-gpu
```

Finished `dev` profile successfully (2026-11-26). No game run.
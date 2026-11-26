# Dynamic-heap fence settle retry (AMD engine)

Surgical port of NVIDIA `engine` `077087a` (*gpu: retry a full dynamic heap after one fence settle*). Credits **cool_fox** for the pattern (DoubleGhosty snapshot `f4b48ad`; same shape as `docs/_queue2_settle_port.md` on the NVIDIA tree).

Worktree `d:\GTA 6 inD3X\vt-amd-settle`, branch `feat/amd-settle-retry`, base `engine-amd` `main` `3d8f3fe`.

## Commit

| Piece | Commit | Result |
| --- | --- | --- |
| cool_fox dynamic retry ×3 in `draw.rs` | `c61288c048d2fcab894ac777e63634f86cd4dde4` | landed |

## What changed

`crates/victory-gpu/src/draw.rs` — three sites where `host.dynamic` can fail because slots are still held by flights in the air. Each now does one `crate::host::settle_for_fence()` and asks again:

- root UAV one-view table (`host.dynamic(1)`)
- root SRV one-view table (`host.dynamic(1)`)
- fresh descriptor table (`host.dynamic(n)`), shared by indirect draws and upload tables

AMD `settle_for_fence` already lives in `crates/victory-gpu/src/host.rs`; no new host logic in this slice.

## Skipped (out of scope)

- cool_fox **BAKE** / `flush_for_bake` / `early_textures` settle paths (`docs/_coolfox_bake_port.md`)
- **Rebar** and other parity gaps (`docs/_amd_parity_port.md`)
- NVIDIA diagnostics `note_why` on root-view failure after retry — AMD paths still return `false` only

## Check

From the worktree:

```text
CARGO_TARGET_DIR=C:\vt-amd cargo check -p victory-gpu
```

Finished `dev` profile successfully (2026-11-26). No game run.
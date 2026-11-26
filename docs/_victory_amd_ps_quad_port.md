# victory-amd `VICTORY_PS_QUAD_READS` (both engines)

Surgical GPL-3 port from **myokex/victory-amd** `crates/victory-shader/src/emit/lower.rs` (`helpers_read` + call sites). No wholesale replace. No commit in this slice. Did not touch `watch.rs` / `HEAP_FAST` / GPU host-draw.

## Problem

At a triangle edge, other pixels of a 2×2 quad are helper lanes. Wave reads return 0 from them on AMD (and can miss helpers generally); hand derivatives via `ds_swizzle` / DPP `quad_perm` then collapse to wrong values.

## Behavior

| Env | Effect |
|---|---|
| unset / any value except `0` | **ON** — pixel-shader quad-local reads use host quad ops (`quadReadLaneAt` / Best AMD `quad_read`) |
| `VICTORY_PS_QUAD_READS=0` | OFF — fall back to wave `read_lane` (pre-port NVIDIA path; AMD matches donor disable) |

## Landed

### `engine/` (NVIDIA Best)

- Added `helpers_read` with `OnceLock` env gate (was missing; only `mesh_quad` used `quad_pick`).
- `ds_swizzle_b32` and DPP: `mesh_quad || helpers_read(quad)` → `quad_pick`, else `read_lane`.

### `engine-amd/`

- Already had always-on `helpers_read` + richer `quad_read` paths for swizzle/DPP.
- Gated that helper with the same `VICTORY_PS_QUAD_READS` OnceLock (default ON). Call sites unchanged.

## Verify

```text
cargo check -p victory-shader   # engine/
cargo check -p victory-shader   # engine-amd/
```

Both **OK** (2026-11-26).

## Not ported

- `HEAP_FAST`, write-watch s2 / `JOURNAL_FREE`, `SYNC_SKIP` — **landed** (separate port notes). Remaining low-rank: `drvwatch`

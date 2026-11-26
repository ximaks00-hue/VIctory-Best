# cool_fox `Detached::release_tables` (AMD engine)

**Ported.** Commit `e0879e0d5f2a1a798a27a8041fef6b1c173101e6` (`e0879e0`) on `feat/amd-release-tables` (`d:\GTA 6 inD3X\vt-amd-release-tables`), parent `engine-amd` `b10d721`.

Surgical port of codec-d/cool_fox `f4b48ad` (NVIDIA Best `engine/` `Detached::release_tables`). Credit **codec-d/cool_fox**.

AMD already returns descriptor slots on the synchronous submit path through `list::tables_done` (`queue.rs`), after `Host::execute`. The late and relay paths are different: `detach` moves that draw state into `Detached`, and `land` does not recycle the newest landed flights until bury lag (16 or 64). Those slots stayed in `Detached::_state` until then. The dynamic pool is 262144 (`DYNAMIC`), more on a portable heap, and that hold dropped draws.

`Detached::release_tables` calls `State::tables_done` when a detached flight has completed, in `Host::relay_land` and `Host::settle`, before the lists are parked for recycle. `tables_done` drains `dynamic` once; the later `Drop` in `recycle` releases nothing again. The synchronous `list::tables_done` call is unchanged. PORT, THIN, HOIST, FSR, and `VICTORY_BAKE_UPLOAD` were not touched.

## Check

```text
CARGO_TARGET_DIR=C:\vt-amd
cargo check -p victory-gpu
```

Finished `dev` profile (2026-11-26). No game run.

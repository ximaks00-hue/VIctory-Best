# cool_fox Wave32 `Tracer::live` guard (AMD engine)

**Ported.** Commit `f92f5cd0e7711779ca9408b5a3cd93b01cb95718` (`f92f5cd`) on `feat/amd-wave32-live` (`d:\GTA 6 inD3X\vt-amd-wave32`), parent `engine-amd` `main` `349b897`.

Surgical port of codec-d/cool_fox `f4b48ad` (also on NVIDIA `engine/`): `Tracer::at` is the instruction site, and `Tracer::live` / `descriptor` push that instruction's EXEC guard into `known` before pruning join edges. A predecessor that skipped the write is not a source of a guarded `image_sample_lz` (Wave32 transmission / eye shaders). Credit **codec-d/cool_fox**.

`made_raw` (VIctory upstream `0b35b7f`) stays. PORT, THIN, HOIST, FSR, and `VICTORY_BAKE_UPLOAD` were not touched.

## Check

```text
CARGO_TARGET_DIR=C:\vt-amd
cargo test -p victory-shader --lib resource::tests
cargo check -p victory-shader -p victory-gpu
```

`resource::tests`: 38 passed, including `a_guarded_access_excludes_dead_lane_edges_at_a_join`. `cargo check` finished `dev` (2026-11-26). No game run.

## Follow-up: `Detached::release_tables`

Not this commit. Gap-audit rank 7. NVIDIA `engine/` and cool_fox call `Detached::release_tables` (`list.rs` → `State::tables_done`) from `host.rs` when a detached submission completes. AMD `engine-amd` has no `release_tables`. Descriptor slots come back through `list::tables_done` on the title list at submit (`queue.rs`), not on detached completion. That hook is a separate `list.rs` / `host.rs` mirror and was left alone.

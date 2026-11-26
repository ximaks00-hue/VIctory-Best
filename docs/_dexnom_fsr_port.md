# DexNom FSR HLE port (engine-amd)

Landed as `3a56fe3` on `engine-amd` main (rebased over plaincopy `efe786e`). Completes work left uncommitted when [fsr-port](71f2a7d5-1805-4c77-afe3-56504c93ed73) stalled after `cargo fmt` noise.

## Landed

- `victory-gpu::external` + list `with_state` visibility tweak
- `victory-hle` `fidelityfx` module + integration test file
- `victory-core` `VICTORY_FIDELITYFX_DIR` / `fidelityfx_dir`
- `fsr_preset.rs` + `run.rs` hook behind `VICTORY_FSR_4K` (default off)
- `victory.example.toml` comment

No AMD SDK DLLs in tree. Provider stays user-supplied.

## Verify

- `cargo check -p victory-gpu -p victory-hle -p victory-core`
- `cargo test -p victory-hle --lib fidelityfx` — 4 passed

## Credit

DexNom/VIctory `64bd58f`, GPL-3.0-or-later. Plan: `_dexnom_fsr_plan.md`.

# DexNom FSR title-image patch (engine-amd)

Landed as `1652bc3` on `feat/fsr-title-image` (worktree `d:\GTA 6 inD3X\vt-fsr-image`, base `engine-amd` `349b897`). Completes the gap left by the provider-only port `3a56fe3`: `VICTORY_FSR_4K` now patches the Series X retail image before the host FidelityFX provider is required.

## Landed

- `apps/victory/src/native_1440p.rs` — DexNom/VIctory `64bd58f` `prepare_fsr_4k` only
- `run.rs` calls it when `VICTORY_FSR_4K` is a preset (`quality` / `balanced` / `performance`), then sets `VICTORY_DISPLAY_MODE=3840x2160` and requires `fidelityfx::serving()` (`VICTORY_FIDELITYFX_DIR` / `-Fsr`)
- Patched bytes publish under `images/fsr-{preset}-4k-sdr`. `PreparedImage::file_name` is the original hash, so the patched copy does not replace the unpatched image cache
- Stock 4K scanout and Settings viewport are left unchanged. Renderer selection at RVA `0x007e9421` becomes renderer 7; the FSR mode/scale sites at `0x028ef69a` (and, except Quality, the scale literal reused at `0x028ef6ac`) match the preset
- Retail gate: BLAKE3 `b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93` plus the donor byte checks. Any other build fails closed with "FSR at 4K is unavailable for this retail game build"

No AMD SDK DLLs in the tree. The provider stays user-supplied.

## Skipped

`native_1440p::prepare` (native 1440p / 1080p-to-1440p **output**, not the FSR 4K patch). It rewrites the SDR mode at `0x0615c100` to 2560×1440, the scanout reservation at `0x0247ad4a`, the temporal scale at `0x028f1e7e`, and the Settings viewport load at `0x058048d4`. DexNom pairs that profile with `victory-gpu` `draw.rs` `native_frontend_viewport`, which runs only when `VICTORY_NATIVE_1440P=1` and stretches a 2560×1440 frontend viewport back to 3840×2160 for shaders `0602c2384acbb3b2` and `a78d088fa55aa495` when the constant buffer still holds the 4K projection. Best AMD `draw.rs` has no `VICTORY_NATIVE_1440P` reader and no `native_frontend_viewport`. Publishing that scanout without the hook would leave the frontend projecting onto a 4K canvas. `prepare_fsr_4k` does not need the hook: it sets `VICTORY_NATIVE_1440P=0` and keeps the stock 4K frontend. Best `dxgi.rs` already reads `VICTORY_DISPLAY_MODE`.

Also not added: DexNom's `VICTORY_FSR_1440P_TO_4K` alias and `play_launcher.rs` `--fsr-*` flags. The existing `-Fsr` → `VICTORY_FSR_4K=quality` gate is unchanged.

## Verify

`CARGO_TARGET_DIR=C:\vt-amd`

`cargo check -p victory-hle -p victory-gpu -p victory --offline` — pass (`Finished dev`, ~18s). The image-patch test still no-ops unless `VICTORY_DISPLAY_PROFILE_TEST_IMAGE` points at the retail build.

## Credit

DexNom/VIctory `64bd58f`, GPL-3.0-or-later. Prior provider slice: `_dexnom_fsr_port.md` (`3a56fe3`). Plan: `_dexnom_fsr_plan.md`.

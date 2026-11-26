# Belobug `cd8dfc0` triage (+169 from `81ebb7b`)

**Donor:** `VIctory-Belobug-AMD` branch `rx9070xt`, tip `cd8dfc0` (2026-11-26). Prior pin `81ebb7b`.  
**Scope:** commits whose subjects are not already on `VIctory-7900XTX` `main`. That leaves three: `cd8dfc0`, `5d6bd84`, `e942896`. The other ~166 subjects match 7900XTX history Best AMD already carries (PORT 5–7, frame interval, output/scale, ambient settle, planes, texture store, cache cores, `SHOW_NEW_LATER`). GPL-2 not considered.

## Verdict

`-Fsr4K` is an **alias only**. Do not re-port `fsr_4k.rs` or HLE `fidelityfx`.  
Texture prelude `5d6bd84` is **not** in Best and is the top remaining port. It is large; left as a note.

## FSR 4K (`cd8dfc0`)

Belobug `apps/victory/src/fsr_4k.rs` `prepare_fsr_4k` matches Best `engine-amd` `native_1440p::prepare_fsr_4k` (retail hash, SDR mode `0x0615c100`, renderer 7 at `0x007e9421`, mode/scale at `0x028ef69a`, quality leaves the stock scale, balanced/performance rewrite the RIP literal). Preset ratios match `fsr_preset.rs`: quality 2560×1440, balanced 2258×1270, performance 1920×1080. Stock scanout and settings viewport stay untouched. Same unit test.

HLE `fidelityfx.rs` is the DexNom upscaler contract already in Best (`3a56fe3`): `amd_fidelityfx_upscaler_dx12.dll`, frame generation refused. Belobug `use_host_dir` returns `Result` and takes a required path. Best takes `Option`, warns, then `run.rs` fails unless `serving()`. Same gate.

Best already does two things Belobug’s `run.rs` does not: `VICTORY_NATIVE_1440P=0` and `VICTORY_RENDER_1080P=0` beside `VICTORY_DISPLAY_MODE=3840x2160`.

Small UX gap left in the engine on purpose: Best `VICTORY_FSR_4K` matching is case-sensitive and untrimmed. Belobug trims and lowercases. The new scripts pass a `ValidateSet` value, so the engine does not need a change.

## Matrix

| Item | Verdict | Why |
|---|---|---|
| Image patch `prepare_fsr_4k` | already in Best | DexNom `3401c43` / `native_1440p.rs`. Byte-level same intent as Belobug `fsr_4k.rs` |
| HLE `fidelityfx` | already in Best | DexNom `3a56fe3`. Provider still external |
| `-Fsr` → `VICTORY_FSR_4K=quality` | already in Best | Kept. Now requires `VICTORY_FIDELITYFX_DIR` (was a warning) |
| `-Fsr4K quality\|balanced\|performance` | **land now** | `Play.ps1`, `play-best.ps1`, Best-Launcher combo (default **off**). Sets `VICTORY_FSR_4K`. Safe defaults unchanged |
| Engine trim/lowercase of `VICTORY_FSR_4K` | defer | Scripts already emit the canonical names |
| `5d6bd84` texture prelude | **defer** | Best still records `CopyTextureRegion` on the sampling list and can be a frame late. Belobug defers to `PreludeUpload` and copies on the prelude list after `refresh()`. ~317 lines across `texture.rs`, `host.rs`, `resource.rs`, `panel.rs`. Not a script alias |
| `e942896` colour HUD (`paint_hud`) | defer | Absent in Best `engine-amd`. Large `host/panel.rs`. Previously treated as research UI |
| `e942896` `from_base(..., own_mips)` | defer | Best `from_base` still takes only `base` and does not clamp `MostDetailedMip` / `MipLevels` to the copy’s own mip count. Small surgical candidate |
| `e942896` `take_batch_buffer` pool | defer | Shared indirect-batch UAV so idle lists do not keep duplicate VRAM. Not in Best |
| `release_tables`, `VICTORY_WARM_BAD` | already in Best | Present on AMD (`list.rs`, `pipeline/make.rs`) |
| PORT 5–7, claims, resolution, FPS unlock, ambient settle, planes, texture store | already in Best | Same commit subjects as 7900XTX; donor refresh already marked them absorbed |
| GPL-2 | skip | Out of policy |

## Ranked remaining (not landed)

1. **`5d6bd84` prelude uploads** — flicker / frame-order. Highest value. Needs a careful port onto Best’s `Step::Texture` path (`defer_texture` still stores `Arc<Staging>`, not `PreludeUpload`) and a playtest.
2. **`from_base` own-mip clamp** — small descriptor fix inside `e942896`. Safe to take alone later.
3. **Shared indirect-batch buffer** — VRAM, same commit, separate from the HUD.
4. **HUD canvas** — product overlay, not a correctness fix. Leave until someone wants the panel.

## Product alias

`-Fsr` and `-Fsr4K` together throw. Either one without `VICTORY_FIDELITYFX_DIR` throws before launch. Launcher combo defaults to `off` and passes `-Fsr4K` only when a preset is chosen.

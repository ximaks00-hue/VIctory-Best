# Neptune_VI — проверка кандидата

Local: `d:\GTA 6 inD3X\Neptune_VI` · HEAD `b900c64` · GPL-3.0-or-later · ~39★.

## Вердикт

**Главный новый донор** из awesome watchlist. Ryzen+NVIDIA порт Neptune (Traffic/imgone) поверх victory-fork / myokex.

| Awesome claim | Факт | Best |
|---|---|---|
| Indirect sanitize (GPU hang) | `CLAMP_AFTER_WRITER` + `INDIRECT_RAW=3` + GPU San | **landed** |
| Ocean copy-back | `OCEAN_READBACK` / texback | Best `TEXTURE_BACK` + **`TEXTURE_BACK_MODES` landed** |
| Black sky | `STALE_KEEP_MS` | **landed** |
| `-GpuTime` | `prof.rs` / `GPU_TIME` | другой API (`GPU_TIMING`) → optional |

## Ранг портов

| Rank | Candidate | Engines | Status |
|---:|---|---|---|
| **1** | Indirect sanitize-after-writer + `INDIRECT_RAW=3` | **both** | **landed** |
| 2 | Black sky `STALE_KEEP_MS` | both | **landed** |
| 3 | `TEXTURE_BACK_MODES` (linear-only filter) | both | **landed** |
| 4 | `CLAMP_BATCH` | both | with #1 |
| 5 | `GPU_TIME` / prof | diag | optional |
| — | core ocean readback | — | **skip** |

Credit: zm0kie; water modes — vx-layer/XTP. Audit: [Neptune_VI](a26ae5d1-3c2d-4413-a511-acd93e79fb46).

# flamingo — donor report

`d:\GTA 6 inD3X\flamingo` · [realblastex/flamingo](https://github.com/realblastex/flamingo) · HEAD `89e131c` · GPL-3 · ~38 commits.

## Identity

victory-fork tuned for RTX 4070. ~10 fps boat cutscene (self). Strong measurement log (`FLAMINGO.md`).

## Unique vs Best

| Item | flamingo | Best | Verdict |
|---|---|---|---|
| Rich OSD (`osd.rs`, F9, GPU temp) | Yes, default full | **Landed** `VICTORY_OSD`, default off, `-Osd` | Done (opt-in). `VICTORY_PANEL` kept. °C needs `nvml.dll` |
| Discord Rich Presence | Yes | No | **Skip** |
| DualSense | Yes | **Landed** wave-2 | Skip |
| Mesh stride X×Y×Z (`a6163f2`) | Yes | **Landed** both shader trees | Done |
| LDS atomics as reads (`89e5d6c`) | Yes | **Landed** both `emit/lower.rs` | Done |
| Skinning / card-decode | Docs + dumps; runs 237–238 black | Open. Experiment **not** ported | Study only — `docs/_flamingo_skinning_osd_port.md` |
| Water transmission volumetrics skip | Diagnosis | — | Later opt-in skip list |

## Order

Mesh stride and LDS atomics landed (always on). OSD landed opt-in. Do not port the every-buffer-copy-on-the-card experiment. Dump hooks still later, diagnostics-only, `VICTORY_DUMP_*`.

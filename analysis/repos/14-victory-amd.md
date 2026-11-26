# myokex/victory-amd — проверка кандидата

Local: `d:\GTA 6 inD3X\victory-amd` · branch **`vi-fx3`** · HEAD `aa8399e` · GPL-3.0-or-later · ~222★.

## Вердикт

Полезный **NVIDIA / Intel hybrid** форк (RTX 4070 + 14700KF), несмотря на имя «amd». Water/`PIPELINE_GATE`/`WIDE_BACK` уже в Best сильнее или равны. **Новые** порты: write-watch s2, `HEAP_FAST`, `SYNC_SKIP`, `PS_QUAD_READS`, `drvwatch`.

## Junk в корне (не ship)

`asdadsada.zip`, `Manual Save.zip`, watermarked PNG, `ITALIA.png` — шум клона / сейвы / промо.

## Ранг портов

| Rank | Candidate | Engines | Status |
|---:|---|---|---|
| 1 | Write-watch s2: `HOLES_KEEP` / `OPEN_RUNS` / `VIEW_RECHECK` / `JOURNAL_FREE` | both | **landed** `_victory_amd_watch_s2_port.md` |
| 2 | `VICTORY_HEAP_FAST` | both | **landed** `docs/_victory_amd_heap_fast_port.md` |
| 3 | `VICTORY_SYNC_SKIP` | both | **landed** `docs/_victory_amd_sync_skip_port.md` |
| 4 | `VICTORY_PS_QUAD_READS` | both | **landed** `_victory_amd_ps_quad_port.md` |
| 5 | `FILL_WAIT` / `MERGE_*` / `TEXTURE_IDLE_MS` | both | low |
| 6 | `drvwatch` + `INDIRECT_WINDOW_CHECK` | NVIDIA first | low–med |
| — | ocean texback / GATE_S / sweep | — | **skip** (Best already) |

Audit agent: [victory-amd](be563563-238d-4f3a-a9ac-76c0584bcfe0).

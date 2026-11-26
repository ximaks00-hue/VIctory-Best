# VIctory-7900XTX — разбор репозитория

Источник: `d:\GTA 6 inD3X\VIctory-7900XTX` (origin `https://github.com/avatarmanz/VIctory-7900XTX.git`).
Агент: [VIctory-7900XTX](4e23a038-a96f-43c8-adbf-ad3301bd4b1e). HEAD pin: `9576c45`.

## 1) Идентичность и родословная

- Форк Marvisak/VIctory; дерево начато с fxceless/victory-fork (`docs/README-fxceless.md`).
- Кредиты: DexNom, Belobug, ZJOU, myokex/victory-amd и др. XCL только как чтение.
- **767** коммитов. HEAD `9576c45` — ambient settle by time. GPL-3.0-or-later.

## 2) Заявленный статус / FPS

- Железо: Win11, i9-12900K, 64 GB, RX 7900 XTX, Series X, RT off.
- City street + renderer patches 1+2: **~53 ms (~19 fps)**; до патчей 57–75 ms (13–17 fps).
- Шейдеры: 25 790 / 25 985. Private memory ~35 GB (рекомендуют 64 GB).
- Старт был 280 ms/frame. Цель 30 fps без RT — не достигнута. Патчи off by default.

## 3) Сильные стороны

- Порт констант/дескрипторов вместо copy-loop (`VICTORY_PORT_*`).
- AMD/RDNA фокус, `VICTORY_RDNA_FLOAT`, `VICTORY_CACHE_CORES`.
- `scripts/play.ps1`, replay, `docs/findings.md`, xtask switch audit.

## 4) Слабости

- Мерцание дальних объектов, light pop-in, texture late, pipeline stutter.
- Watchdog при записи кадра. Device loss «likely fixed, not proven».
- NVIDIA FPS в этом README нет.

## 5) Портить в Best

| Путь | Зачем |
|---|---|
| `crates/victory-gpu/src/port.rs` + `port_descriptors.rs` | Главный FPS-выигрыш на 7900 XTX |
| `crates/victory-gpu/src/list/thin.rs` | Thin list → worker threads |
| `crates/victory-gpu/src/host/card_steps.rs` | Card-side fills |
| `crates/victory-gpu/src/ambient.rs` | Stand-in GI без RT |
| `crates/victory-loader/src/frame_rate.rs` | FPS unlock (opt-in) |
| `crates/victory-gpu/src/replay/` | A/B без тайтла |
| `scripts/play.ps1`, `docs/findings.md` | Воспроизводимые пресеты |

## 6) Топ-5 свитчей

1. `VICTORY_PORT_CONSTANTS=1`
2. `VICTORY_PORT_DESCRIPTORS=1`
3. `VICTORY_THIN=1`
4. `VICTORY_AMBIENT` / `VICTORY_AMBIENT_SETTLE`
5. `VICTORY_FRAME_INTERVAL_MS`

## 7) Оценки (1–10)

| Ось | Score |
|---|---|
| Performance claims | 6 |
| AMD support | 8 |
| NVIDIA support | 3 |
| DXIL/shaders | 8 |
| Memory layer | 4 |
| Diagnostics | 8 |
| UX/launcher | 5 |
| Docs | 8 |
| Stability claims | 4 |

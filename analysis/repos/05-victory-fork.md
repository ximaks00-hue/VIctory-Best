<!-- agent: 182acb1f-621c-4d54-a375-27aef321c166 -->

# Отчёт: `d:\GTA 6 inD3X\victory-fork`

Источник фактов: `README.md`, `diagnostics\README.md`, `docs\architecture.md`, `docs\fork-ray-tracing.md`, `docs\asset-policy.md` и `git` на `main`. Цифры, которых нет в этих файлах, не добавлялись.

## 1. Identity & lineage

- Репозиторий на диске: `d:\GTA 6 inD3X\victory-fork`. Remote: `origin` → `https://github.com/fxceless/victory-fork.git` (`main` совпадает с `origin/main`).
- По `README.md` (строки 1–19) это WIP-форк [VIctory](https://github.com/Marvisak/VIctory) (Marvisak), GPL-3.0-or-later. Заявленная цель — чтобы мир одной конкретной сборки рендерился и был играбелен на одном ПК. Игровых файлов в репозитории нет.
- Дополнительные источники в credits: XCL (ivall) как референс, код guard’ов страниц от myokex (`victory-amd`, коммит `c6dc4d8`), read-beside от Joshua Odom (`10ea38e`). README пишет, что история upstream сохранена «ниже единственного коммита» форка; `git log` показывает длинную собственную историю поверх этого, а не один коммит.
- Коммитов: **319**. HEAD: `f6a09d3ba4ca425e71429ddbcb43b18ad507202a`, автор fxceless, 2026-11-26 03:31:23 −0500.
- Сообщение HEAD: *«The texture pass on its own thread measured (+40 % world frames at the boat); legacy multiply-add as RDNA 2 runs it; 32-bit integer typed views move bits; removal and world-frame instruments; placed-slot census; skin-bake sources and reaper off by default»*.

## 2. Заявленный статус / FPS / железо (цитаты)

Из `README.md`, блок «Status of this fork (2026-11-26, 09:00 UTC)»:

> «Playable, slowly: about 8 to 9.5 world frames per second at the first boat mission (the console runs 30), 10 to 14 in lighter views.»

> «Tested on one machine: Windows 11, Intel i7-14700KF, NVIDIA RTX 4070 12 GB, 32 GB RAM. The Series X profile is used throughout.»

Кадры мира (тот же раздел, строка про frame rate):

> «8.2 to 8.6 world frames a second at the first boat mission at 3,000 to 5,000 draws, 9.5 over a whole standing run (runs 311, 312, 315, 316 …) … with the texture pass on its own thread (`VICTORY_HEAP_WORKER=1`; 6.2 to 6.7 without it). 10 to 14 fps at 500 to 1,500 draws. The thread that prepares submissions is the limit (about 70 ms of a usual frame); the card is at work about 9 ms.»

Новее, 09:00 UTC:

> «raises the world frame rate at the boat from 6.2 to 6.7 to 8.65, 9.50 and 9.53 frames a second (three launches each way).»

Память в том же статусе: «about 23 to 27 GB of the PC's 32 GB and 9.2 to 9.6 GB of the card's 10.3 GB budget». Меню: «works, 30 fps (as upstream)».

Оговорка по доказательствам: логи в `diagnostics\` доходят до run 309 (`diagnostics\README.md`). Прогоны 311, 312, 315, 316, 318 в дереве логов не лежат — цифры 8.2–9.53 есть только в `README.md`.

Upstream-секция того же README (после разделителя, «Status (2026-11-23)») описывает **не этот форк**: «Not playable yet», мир 0.5–1.8 с/кадр, тест на AMD RX 6700 XT.

## 3. Сильные стороны, которые видны в дереве

- **Журнал прогонов с числами.** `diagnostics\README.md` плюс ~30 scrubbed-логов (run 281–309, два timing-файла). Политика публикации: `docs\asset-policy.md`, раздел Run logs.
- **Измеренные переключатели, часто off by default.**
  - `VICTORY_HEAP_WORKER=1`: свой поток текстур; README: +40 % world frames у лодки; код `crates\victory-gpu\src\heap_worker.rs`. В run 309 (`diagnostics\README.md`) pass 96–116 ms → 33 ms, presented fps почти не вырос (9.3 против 9.1–9.6) — выигрыш зависит от сцены.
  - `VICTORY_LOOKUP_CACHE=1`: README, run 293: около **14 ms** кадра (фит 84 ms + 13.6 ms на 1000 draw, ±~7), ~540 000 запросов host-копии буфера, **89 %** без лока; recording threads −57 ms. Код: `crates\victory-gpu\src\shadow.rs` (~строка 4290).
- **Единственный заявленный стенд — NVIDIA.** RTX 4070 12 GB, i7-14700KF. Отдельно: debug layer (runs 283, 289), отказ 64-lane compute на 32-lane карте, cap constant view после device removal на NVIDIA у автора PR #911.
- **Инструменты стабильности и кадра** (README «Tools and diagnostics» и секции 2026-11-25/26): `VICTORY_D3D12_DRED=faults`, `drvwatch.rs` (`VICTORY_DRIVER_WATCH`), память в момент removal, `framelog.rs`, `cardmeter.rs`, `fpsbox.rs`, `profile.rs`, встроенный кадр `shot.rs` (`VICTORY_SHOT`).

## 4. Слабости и известные проблемы (README)

Из статуса и «Known problems»:

- Тени и всё, куда не падает прямой свет, **чёрные**: RT bounce / lamp / sun shadows не работают (`docs\fork-ray-tracing.md`: «nothing is lit by ray tracing yet»).
- **Потеря устройства через 30–50 минут**: `0x887A0005`, без события драйвера (runs 277, 279); один hang через 6 минут с двумя driver events (run 276). Причина не найдена. Четвёртая потеря (38 мин, `DRED=faults`): page fault address не сообщён.
- Память: ~24 GB процесса, карта почти полная (9.2–9.6 из 10.3 GB budget), текстуры выбрасываются и создаются заново.
- Интерьер первой игровой комнаты иногда не рисуется после катсцены.
- Series S (`--console series-s`, run 304): картинка чёрная, не разбирали. `VICTORY_DISPLAY_MODE=1920x1080` (run 303) тайтл игнорирует: present 3840×2160, буферы 2560×1440.
- Много правок помечены `shortcut:` и завязаны на этот тайтл и этот GPU. Часть свитчей измерена как нулевой или отрицательный выигрыш и оставлена выключенной (`HEAP_SYNC_CUT`, `LIGHT_REFRESH`, `WIDE_REFRESH`, `STAGING_POOL`, `SHADER_OPT=127` чернил воду).
- В тяжёлой уличной сцене 7000–9000 draw: кадр 157–195 ms (run 291).

## 5. Ассеты, которые имеет смысл переносить

| Путь | Зачем |
|------|--------|
| `d:\GTA 6 inD3X\victory-fork\diagnostics\` + `diagnostics\README.md` | Единственный в дереве корпус A/B: какой свитч, какая сцена, fps, локи, VRAM. Без игровых имён (scrub). |
| `crates\victory-gpu\src\framelog.rs`, `cardmeter.rs`, `fpsbox.rs`, `profile.rs`, `shot.rs`, `drvwatch.rs`, `backreads.rs` | Кадр, время GPU по спискам, оверлей, сэмплер, кадр без RenderDoc, журнал драйвера, учёт copy-back. |
| `crates\victory-gpu\src\heap_worker.rs` | Измеренный вынос texture pass; нужен `VICTORY_LATE_WAIT`. |
| `crates\victory-gpu\src\shadow.rs` (lookup cache, card buffers) | Кэш host-копий и мелкие буферы в VRAM (`VICTORY_CARD_BUFFERS_MIN_KB`). |
| `crates\victory-gpu\src\texback.rs` | `VICTORY_TEXTURE_BACK`: без него лодки тонут и миссия падает (runs 275/276). |
| `crates\victory-shader\src\emit\bitcode\opt.rs`, `emit\mod.rs` | `VICTORY_SHADER_OPT`: −~43 % host instructions, ~20 ms GPU на тестовой машине (`README.md`). |
| `crates\victory-shader\src\bvh.rs`, `emit\intersect.rs`, `docs\fork-ray-tracing.md` | Эмуляция `image_bvh*_intersect_ray` в DXIL, 311 GPU-кейсов против Rust-референса. Свет в игре ещё не даёт. |
| `docs\architecture.md`, `docs\asset-policy.md` | Карта крейтов и правило «в репозитории нет ассетов игры». |

## 6. Пять отличающих `VICTORY_*`

1. **`VICTORY_HEAP_WORKER=1`** — единственный свежий измеренный прирост мира у лодки (6.2–6.7 → 8.65 / 9.50 / 9.53). Off by default. `heap_worker.rs`.
2. **`VICTORY_TEXTURE_BACK=1`** — вода и плавучесть лодок; без него миссия срывается сразу. Off by default. `texback.rs`. README: в одном прогоне затем потеряли карту; причинность не доказана.
3. **`VICTORY_LOOKUP_CACHE=1`** — ~14 ms кадра и 89 % попаданий без лока на ~540k запросах. Off, пока свой прогон не подтвердил (комментарий в `shadow.rs`). Run 293 это как раз и есть.
4. **`VICTORY_SHADER_OPT`** — пакет чисток DXIL включён по умолчанию (`=0` выключает); заявлено −43 % инструкций и ~20 ms GPU. Бит широких scalar load (`=127`) выключен: в run 277 чернил воду.
5. **`VICTORY_CARD_BUFFERS_MIN_KB=64`** вместе с `VICTORY_CARD_BUFFERS_MB=1280` — мелкие host-копии уезжают в VRAM: списки тайтла 68.0 → 49.8 ms GPU, кадр 114.9 → 109.7 ms (runs 274–275). Off by default. Хеш на весь 64 KiB удорожает send-and-hash (11.6 → 23.0 ms); `VICTORY_CARD_HASH_LEN=1` это режет и в «лучшем» сете run 279 уже был.

Рядом, но слабее как «фича продукта»: `VICTORY_SHOT` (встроенный кадр), `VICTORY_D3D12_DRED=faults` (дешёвый DRED; полный `=1` ~50 ms/кадр), `VICTORY_CARD_SYNC_BATCH` (13.2 → 4.5 ms карты в run 300, выигрыш кадра не заявлен).

## 7. Оценки 1–10

Шкала: насколько сильно и подтверждённо это выглядит **в этом форке**, не «насколько честно написан README».

| Критерий | Оценка | Опора |
|----------|--------|--------|
| Performance claims | **6** | Мир 8–9.5 fps против 30 на консоли; submit ~70 ms, GPU ~9 ms. Цифры с A/B, но абсолютная скорость низкая, многие свитчи без прироста кадра. Прогоны 311+ в `diagnostics\` отсутствуют. |
| AMD support | **2** | Статус форка снят только на RTX 4070. Есть эмуляция legacy mad «as RDNA 2» (HEAD, PR #1026 в README). Живого AMD-прогона в статусе форка нет. RX 6700 XT — это upstream README, «Not playable yet». |
| NVIDIA support | **8** | Весь игровой статус — RTX 4070: лодка, вода, debug layer, device removal, 32-lane волны. Долгие сессии всё ещё кончаются `0x887A0005`. |
| DXIL / shaders | **7** | Список фиксов в «What this fork changed», `SHADER_OPT`, 59/64 trace programs, BVH в DXIL с GPU-тестами. RT мир не освещает; 5 shadow-mask не транслируются; часть compute хочет 64-lane. |
| Memory layer | **6** | View guard, card buffers, windows, lookup cache, split remap в framelog (run 307: почти всё время в syscall). Цена: 23–27 GB RAM и карта у бюджета. |
| Diagnostics | **9** | framelog, card meter, shot, profiler, driver watch, fps box, опубликованные логи 281–309. |
| UX / launcher | **3** | CLI `victory.exe run`, fps в заголовке и `fpsbox.rs`, клавиатура как геймпад. Отдельного лаунчера в Getting started нет. |
| Docs | **8** | Длинный датированный README с номерами прогонов, `docs\architecture.md`, `docs\fork-ray-tracing.md`, `diagnostics\README.md`. Фраза про «один коммит форка» расходится с 319 коммитами. |
| Stability claims | **4** | Пролог и первая лодочная миссия пройдены; карта теряется через 30–50 минут, причина открыта. Автор это прямо пишет, а не обещает стабильную сессию. |

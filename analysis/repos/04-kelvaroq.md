<!-- agent: 57267e14-cd99-46fb-834c-05c54e9537fa -->

# Kelvaroq — отчёт по репозиторию

Источник: `d:\GTA 6 inD3X\kelvaroq` (origin historically `https://github.com/fablinoo/kelvaroq.git`). **2026-11-27:** canonical org is [stellarr-studio/kelvaroq](https://github.com/stellarr-studio/kelvaroq) — local clone `kelvaroq-stellarr` matches tip **`e062a82`** bit-identical; no new code vs pinned Best donor. Версия пакета `0.2.0` (`Cargo.toml`).

## 1. Идентичность и происхождение

Xbox Series X|S → Windows x64, Rust, DirectX 12. Нативный движок собран на **VIctory** (Marvisak: загрузчик, рантайм, D3D12, рекомпилятор шейдеров) и **victory-fork** (fxceless). Kelvaroq пинит форк на `f85101b6095e8cf3cecf8f0647cc7f5428daa177`, накладывает `native/patches/` и подмешивает крейт `native/kelvaroq-render` (`documentation.md`, `scripts/build_native.py`).

| | |
|---|---|
| Коммитов | **44** |
| HEAD | `0a3c30d0fd5d5f01e0de932706039b793ae8b0c9` |
| Сообщение HEAD | «Launcher: hardware detection (GPU vendor and model, VRAM, driver, D3D12 requirements, CPU, RAM, Windows build) and automatic engine settings per configuration, with a Custom mode» |
| Автор / дата | Stellarr Studio, 2026-11-26 |
| Лицензия | GPL-3.0-or-later; `research/` — GPL-2.0-or-later (Unicorn GPLv2) |

Своё у Kelvaroq, по README: лаунчер, `native/kelvaroq-render`, патчи, reference-движок (Unicorn) и инструменты замеров. Аудио, ввод и загрузчик — VIctory.

## 2. Заявленный статус, FPS, железо (цитаты README)

Бейджи: `status-playable · ~10 fps`, `target-30 fps @ 3840×2160`, `tested on-RTX 5080`, «Ranked #1 of 44» (проверка трекера 25 Nov 2026, 21:02 UTC): «furthest along, two steps short of its "playable" bar of 20 fps and 30 minutes without a crash».

Цель: «a playable scene at 3840×2160 and 30 rendered fps» на NVIDIA и AMD.

Собственный код игры без отрисовки: «locked **30 fps**» в тяжёлой сцене пролога (5 331 heavy frames, 99-й перцентиль 33.9 ms). Через слой совместимости — «about **130 ms** a frame». GPU «sits idle most of the frame». Около двух третей лишних ~100 ms — синхронизация двух копий памяти.

Публичная сборка:

> «The prologue is playable at about 10 rendered fps in typical views and 7 to 8 fps in its heaviest scenes.» Все цифры ниже — пролог, **3840×2160, RTX 5080**. Heavy frame = present с ≥ 3 000 draws.

| Стадия | Медиана | p95 | Mean | Mean fps | Heavy frames | GPU busy |
|---|---:|---:|---:|---:|---:|---:|
| Experimental branch before the port | 254.9 ms | — | — | — | — | — |
| Port to victory-fork, 0001–0037 | ~235 ms | — | — | — | — | — |
| 0038–0040 | 198.3 ms | 312.4 ms | 221.1 ms | 4.5 | 959 | ~78% |
| 0041–0042 | 119.8 ms | 207.8 ms | 137.0 ms | 7.3 | 1 564 | ~35% |
| 0044–0048 | **108.5 ms** | **261.5 ms** | **132.2 ms** | **7.6** | 1 648 | ~30% |
| Цель 30 fps | 33.3 ms | — | — | — | — | — |

Три прогона начального порта: медианы 215, 235 и 255 ms. A/B: та же сейва, тёплый pipeline cache, 300 s.

Внешний плейтест (одна сессия): Ryzen 9 7950X, **RTX 4090**, 32 GB DDR5, **2560×1440**, **36 min 46 s без краша**. Mean fps **10**, median **11**, max/min **20 / 1**. После 10 мин: 10.9 fps mean, ~9 minimum, кадр ~92 ms, CPU ~15%. RAM: пик 15.5 GB, затем ~10.5 GB, затем ~7 GB.

Железо стенда в `documentation.md` § «Matériel effectivement testé»: Windows x64, **Ryzen 9 9950X3D**, **64 GB**. Проба D3D12 2×2: **RTX 5080** `10de:2c02` и встройка **AMD Radeon Graphics** `1002:13c0`. Драйвер прогонов тяжёлой сцены: **621.14**. Стол 3440×1440 @ 144 Hz; презентация Series X — 3840×2160, окно подгоняется к рабочему столу.

Слой памяти (ещё не в публичном движке): «copies per frame down from over 100 MB to under 8 MB in the first scenes».

## 3. Уникальные сильные стороны

**Тезис слоя памяти.** Консоль — одна память, ПК — две. Публичные проекты, по их замерам на той же машине, крутят copy loop (2–12 fps в открытом мире). Kelvaroq утверждает, что ранние попытки убрать цикл ломались не из‑за игры. Новый слой в тестах; публичные изменения движка отложены, пока слой не проверен на всю игру, не появятся DLSS/FG и не пройдут тесты (`README.md`).

**Патчи 0041+ с протоколом.** 0041: mesh draws через amplification (`launch.hlsl`), без clamp-pass и полных ожиданий между mesh draw; GPU-хеш 64 потока на блок. Медиана тяжёлого кадра −40% (198.3 → 119.8 ms). 0044: копии ≥256 байт in-process (`rep movsb`), пики >1 s убраны. 0045: один `GetWriteWatch` на резервацию и submission (129 → 110 ms в A/B). 0046/0048: async present, не больше двух кадров вперёд (p95 568 → 262 ms). После этого критический путь — поток подготовки/submit (~86 ms), GPU ждёт его (`README.md`, `documentation.md`).

**Лаунчер.** `Kelvaroq.exe`: WPF (.NET 4.8), схема настроек 2, drag-and-drop, preload шейдеров, монитор `Kelvaroq.exe --monitor`, снимки сейвов (SHA-256, 8 последних + 14 UTC-дней), 6 языков, проверка GitHub раз в 24 ч. Профили железа: FL 12.0, SM 6.6, mesh shaders, binding tier 3, root signature 1.1; бюджеты `VICTORY_TEXTURE_STAGE_MB` / `CARD_BUFFERS_MB` / `QUEUE2_LANDING_MB` по VRAM и RAM (`README.md`, `src/launcher/Hardware.cs`).

**Исследования.** Unicorn-reference (`boot`/`inspect`), сравнение нативных прогонов (`research/native_workload.md`, `research/compare_native_*.py`), шейдерный стенд GFX10 на RTX 5080 (`scripts/check_shaders.py`): 8 sign-extension и 64 texture samples совпали.

**NVIDIA.** Основные FPS — RTX 5080 @ 4K; внешняя сессия — RTX 4090 @ 1440p; тесты mesh launch, ReBAR и шейдеров явно на 5080. Упоминание RTX 4070 в доке — замер **счётчика форка** (102 ms из 130), не собственный прогон Kelvaroq.

## 4. Слабости и известные проблемы (README + документация)

Из README (незакрытые пункты):

- Синхронизация памяти всё ещё ~2/3 тяжёлого кадра; слой не в публичной сборке и не настроен на open world.
- ~7% draw отбрасываются; в основном нет структур ray tracing (~515 dropped draws/кадр — `documentation.md`).
- Текстуры ждут место при полной VRAM.
- 64-lane compute на 32-lane GPU не сделан. Семь compute pipeline отвергнуты: wave64 на карте с 32 полосами; форсировать 32 «дало бы ложные результаты».
- ~1 400 clamped indirect calls на кадр (не-mesh и compute).
- Нет DLSS / frame generation. 30 fps не достигнуты.
- Внешний тест: одна сессия, пролог и первая миссия; монитор перезапускали; первый мониторинг смотрел процесс лаунчера; 15% CPU не локализует узкое место; «still far from smooth»; рост памяти в этой сессии не было, но утечку одна сессия не исключает.
- Трекер: до их планки «playable» (20 fps и 30 мин без краша) не хватает двух шагов — 36 мин есть, 20 fps нет. Бейдж «playable · ~10 fps» и эта планка расходятся по определению.

Из `documentation.md` (не все цифры — текущий публичный билд; часть — ранние инструментированные окна):

- Дискретная AMD, RTX 5070, «débit du jeu, textures du jeu et stabilité en charge» — «restent à qualifier».
- Два прогона остановились на точечном отказе чтения DirectStorage; причина не изолирована.
- В плече B (0041) ~30 s был полный dynamic descriptor heap («no free dynamic descriptor slots»); причина не установлена.
- Ранние окна `kelvaroq play`: медианы 601 ms и 731–1043 ms (0.85–1.18 fps на 30 present после второй метки). Док прямо говорит: этот прогон не доказывает ни общий выигрыш FPS, ни исчезновение пропавших объектов.
- 0047 (порядок сигнатур DXIL): в этой сцене «aucun effet mesurable» — драйвер шейдеры уже принимал.
- Пропавшие текстуры: тест на сцене «reste à établir».

Патчи **0049–0064** влиты, но по сообщению коммита «tous coupés par défaut sauf le préchargement et le relevé». В патчах это видно по флагам: `VICTORY_UMA=1`, `VICTORY_LAZY_REMAP=1`, `VICTORY_NO_DRAWS=1` и набор флагов 0060 включаются только если переменная **равна `1`**.

## 5. Активы, которые стоит переносить

| Путь | Зачем |
|---|---|
| `native/patches/0041-mesh-launch-wide-hash.patch`, `0042-clamp-merge-counters.patch` | Самый большой измеренный выигрыш кадра (−40% медианы) за счёт запуска mesh на GPU и широкого хеша. |
| `native/patches/0044-copy-plain.patch`, `0045-watch-reservation.patch`, `0046-async-present-frame-waits.patch`, `0048-async-present-default.patch` | In-process copy, один write-watch на резервацию, async present. Это то, что довело публичный билд до 108.5 ms. |
| `native/patches/0038-direct-constants.patch`, `0039-rebar-copies.patch`, `0040-async-submit-defaults.patch` | Константы с GPU-копии, ReBAR для read-only, submit вне потока игры. |
| `native/patches/0062-remap.patch`, `0063-uma.patch` | Ленивый remap и UMA «класса A» — задел тезиса «одна память». В публичном профиле выключены. |
| `native/patches/0047-signature-order-lane-masks.patch`, `0052-wave64.patch`, `0056-raytracing.patch` | DXIL/lane masks, спаривание wave64, RT. 0052/0056 по умолчанию не активны. |
| `native/kelvaroq-render/src/` (`residency.rs`, `dirty_ranges.rs`, `shadow_bytes.rs`, `upload_pool.rs`, `heap_ranges.rs`, `pacing.rs`, `texel_rows.rs`) | Свои алгоритмы тайминга и резидентности текстур, не форк. Описание крейта: «Frame timing and texture residency». |
| `research/kelvaroq_reference/` (`cpu.py`, `memory.py`, `graphics_memory.py`, `kernel.py`, `vector.py`, `synchronization.py`, …) | Независимый CPU/ABI/память/графические VA на Unicorn. Лицензия GPL-2.0-or-later. |
| `research/native_workload.md`, `research/compare_native_workload.py`, `research/compare_native_frames.py` | Протокол A/B: якоря по mesh/pixel, p50/p95, счётчики `KELVAROQ_WORKLOAD`. |
| `research/check_shader_reference.py`, `scripts/check_shaders.py` | Фиксированные PR переводчика GFX10 и сверка на названном адаптере. |
| `scripts/build_native.py` | Воспроизводимая сборка: fetch пина, патчи по порядку, `build.json`. |
| `src/launcher/` (`Hardware.cs`, `App.cs`, `Storage.cs`, `Archive.cs`, `Updates.cs`, `controls.xaml`, `locales/*.json`) | Профили GPU, сейвы, i18n, обновления. |
| `src/hardware.rs`, `src/monitor/`, `src/preload.rs`, `scripts/run_report.py` | Детект адаптера, живой монитор, preload, HTML-отчёт сессии. |
| `documentation.md` | Протокол тяжёлой сцены, переключатели `VICTORY_*`, разбор 0038–0048. На французском. |

## 6. Главные отличия (фичи и патчи)

1. Публичный тезис «убрать copy loop», а не ускорять его; первый замер только на первых сценах (>100 MB → <8 MB), в релиз не вошло.
2. **0041** — amplification перед переведённым mesh shader; GPU сам читает indirect record. GPU busy ~78% → ~35%.
3. **0044–0048** — копии в процессе, write-watch по резервации, async present, правка порядка DXIL-сигнатур.
4. Лаунчер с автобюджетами под VRAM/RAM и `VICTORY_WAVE64_PAIRED` (по README default 0, пока нет валидации на физическом GPU).
5. Reference-стек (Unicorn + векторный декодер) отдельно от нативного `kelvaroq-engine.exe`.
6. Флот **0049–0064** (XCL, stand-in, grouped indirect, wave64, RT, lazy remap, UMA, no-draw) есть в дереве, но выключен, кроме preload и монитора.

В дереве **61** файл патчей (`0000`–`0064`); номеров `0003`, `0007`, `0008`, `0011` нет. Док говорит, что старые диагностики DirectStorage `0007` и `0013` «остаются в истории» Kelvaroq.

## 7. Оценки (1–10)

Оценки — про силу **доказательств в этом репо**, не про маркетинговый бейдж.

| Ось | Оценка | Опора |
|---|---:|---|
| Performance claims | **6** | Протокол, A/B, перцентили, железо и оговорки есть. Публично 7.6 fps mean (4K, тяжёлые кадры) и ~10 fps (1440p). Цель 33.3 ms не достигнута. Слой памяти не в публичном билдe. |
| AMD support | **2** | Игра на дискретной AMD не замерена. Есть только пиксельная проба встройки `1002:13c0`. Док прямо откладывает квалификацию. Wave64 pairing выключен. |
| NVIDIA support | **7** | RTX 5080 — основной стенд (FPS, шейдеры, mesh, ReBAR); RTX 4090 — одна внешняя сессия. DLSS нет. RTX 4070 в доке — цифра форка. |
| DXIL / шейдеры | **6** | Стенд GFX10 на 5080 (8+64 совпадений), патч 0047. Wave64 на wave32 и RT не закрыты; 7 compute pipeline отвергнуты; 0047 в сцене FPS не сдвинул. |
| Memory layer | **5** | Диагноз и патчи копии (0038–0045) измерены. UMA/lazy remap (0062, 0063) выключены. Заявленное падение до <8 MB — «in testing», без таблицы протокола как у 0041–0048. |
| Diagnostics | **7** | `--monitor`, `KELVAROQ_WORKLOAD` / `FRAME_TIMINGS`, сравнение логов, HTML-отчёт. Внешний тест сам указывает, что 15% CPU узкое место не находит. |
| UX / лаунчер | **8** | Рабочее пространство, профили железа, сейвы, 6 языков, preload, офлайн-режим. Это единственный крупный кусок, который описан как готовый в v0.2.0. |
| Docs | **8** | README с таблицами и `documentation.md` с решениями и флагами. Минус: французский техдок и старые окна 0.85 fps легко смешать с текущими 108.5 ms. |
| Stability claims | **5** | Меню, управление, HUD, пауза; одна сессия 36 мин без `*.crash.log`. Плюс отказы DirectStorage, полный descriptor heap в одном A/B, оговорка про утечку и узкий охват (пролог + первая миссия). |

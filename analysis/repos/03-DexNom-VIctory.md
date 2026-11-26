<!-- agent: 12b6078d-accf-47c3-bda9-2690ecb37890 -->

## DexNom RayTime (AMD) — `d:\GTA 6 inD3X\VIctory`

Источник: локальный git (`origin` = `https://github.com/DexNom/VIctory.git`) и файлы репозитория. Заявленный в README коммит ZSlayerHQ `99f8834` в этом клоне **отсутствует** (`git cat-file` не нашёл объект).

### 1) Identity и lineage

| | |
| --- | --- |
| Имя в README | **DexNom RayTime (AMD)** |
| Remote | `DexNom/VIctory` |
| HEAD | `64bd58f5fb794216894bc0e33e03a3a64d19c347` |
| Сообщение HEAD | `Document experimental NVIDIA test modes` (2026-11-25, Codex) |
| Всего коммитов | **551** |
| Слой DexNom | **19** коммитов от `570a941` («Publish DexNom Runtime Radeon sources…») до HEAD. Родитель этого слоя — `940d32f` («GPU: a marked page's copy-back does not save the page for its own copy»), он есть в истории. |

По `README.md` (раздел Credits) это community fork **Marvisak/VIctory**. Основа Radeon-рендера — **ZSlayerHQ/victory-world-runtime**, «integrated revision» `99f8834` (в этом клоне объекта нет). XCL назван независимым ориентиром по шейдерам и CPU/GPU-синхронизации. Лицензия: GPL-3.0-or-later. `Cargo.toml`: `version = "0.1.0"`, `rust-version = "1.88"`.

`README.upstream.md` — вложенный старый текст (myokex/victory-amd @ `070df42`, JoshuaO22, fxceless/victory-fork и статус upstream VIctory от 2026-11-23). Текущий README прямо отделяет его от этого снимка. Цифры FPS из `README.upstream.md` ниже **не** используются как статус DexNom.

### 2) Заявленные статус, FPS, железо

Из `README.md`:

- Железо: **RX 7900 XTX 24 GB**, **Core Ultra 9 285K** (24 ядра), **64 GB DDR5**, **Windows 11 Pro build 26200**.
- Профиль: Series X, ray tracing on, рендер **2560×1440**, **FSR 4.1.2 Quality**, вывод **3840×2160**.
- «A fresh public download reached the City waterfront… Warm samples reached about **1.1–1.3 FPS** with **zero dropped draws**. Some materials still rendered black.»
- «Frame times can still reach **several seconds**.»
- AMD — primary / best-tested. NVIDIA: «**NVIDIA gameplay is untested.**»

Из `BENCHMARK.md` (City, RX 7900 XTX, один before/after, кадры 31–80):

| | До write tracking | После |
| --- | ---: | ---: |
| Mean frame time | 3 469 ms | **969 ms** |
| Average FPS | 0.29 | **1.03** |
| Median | 3 355 ms | **936 ms** |
| p95 | 4 457 ms | **1 214 ms** |
| Wait на guest memory reads | 2 036 ms | **95 ms** |
| Draws/frame | 12 583 | 12 520 |

Там же, indoor, builder по умолчанию выключен: **3.52 vs 4.05 FPS**, p95 **432 vs 352 ms** (одна прогонка нового билда). Счётчик traversal: 6 074 512 node visits и 848 in-range triangle candidates к кадру 1 204 (накопительно, один шейдер).

### 3) Сильные стороны относительно типичного VIctory-форка

Всё ниже есть в дереве и в 18 коммитах после publish-снимка `570a941` (82 файла, +16 856 / −2 114).

- **FSR 4.1.2 как замена TAA.** `crates/victory-hle/src/modules/fidelityfx.rs` подменяет `amd_fidelityfx_loader_xbox.dll` PC-библиотекой `amd_fidelityfx_upscaler_dx12.dll`. Пресеты Quality / Balanced / Performance: `apps/victory/src/fsr_preset.rs` (масштабы 2/3, 1/1.7, 0.5). Профиль 1440p→4K: `apps/victory/src/native_1440p.rs` (жёсткая привязка к хешу retail-сборки).
- **RT на Radeon, не «выключено».** `docs/fork-ray-tracing.md`: 52 builder-шейдера прошли валидацию и создали пайплайны на 7900 XTX; пересечения эмулируются в DXIL (`crates/victory-shader/src/bvh.rs`, `emit/intersect.rs`). Режим static BVH: `crates/victory-gpu/src/pipeline/ray_tracing.rs`.
- **Setup.cmd.** `Setup.cmd` → `Setup-DexNomRuntime.ps1`: выбор exe, `Initialize-FormatTables.ps1`, `cargo build --locked --release -p victory --features diagnostics --bins`, установка в `%LOCALAPPDATA%\DexNom Runtime`, три ярлыка (обычный, Experimental RT `--rt`, FSR Quality 4K с полным набором флагов).
- **AMD-фокус с явной границей NVIDIA.** Базовый ярлык заточен под Radeon+FSR. Для NVIDIA README предписывает `--no-rt`, без FSR, `VICTORY_FSR_4K=0`, `VICTORY_AMBIENT_FALLBACK=1`.
- **Диагностика и методика.** `BENCHMARK.md`, `logs\latest.txt`, флаги `--capture-readbacks`, `--rt-write-stats`, `--lighting-trace`. Прогрев: `victory-warm.exe`.
- **Документы этого снимка:** `README.md`, `BENCHMARK.md`, `docs/fork-ray-tracing.md`, `docs/architecture.md`, `docs/asset-policy.md`.

### 4) Слабости и известные проблемы (README / BENCHMARK)

- Тёплый City с RT+FSR: порядка **1 FPS**; кадры всё ещё могут быть **несколько секунд**.
- Чёрные материалы: «Some materials still rendered black»; «Some dock objects still appear black»; те же доки были тёмными и с выключенным ray-structure builder. Эффект правок на FPS «still being tested».
- Освещение RT «still experimental»; проверка каждого bounce открыта (`docs/fork-ray-tracing.md`).
- `BENCHMARK.md`: каталог страниц всё ещё может исчерпать **1 023** backing-copy слота (промах = ноль или потерянная запись). Позже README («Changes in this snapshot») пишет, что каталог **может расти дальше 1 023** и старые command list сохраняют свои view. Оба утверждения в дереве; какое из них соответствует последнему коду, README и BENCHMARK расходятся.
- Copy-back, VRAM и стабильность frame time вынесены в «Things to Be Done».
- NVIDIA не тестировался. Провайдер FSR **не в репозитории** (`VICTORY_FIDELITYFX_DIR` / папка `fidelityfx`). `bcpack-tables.bin` в git не отслеживается; его подкладывает setup (`docs/asset-policy.md`).
- `native_1440p.rs` отказывается работать, если хеш exe не равен `b99f876b…239e93`.

### 5) Ассеты, которые имеет смысл переносить

| Путь | Зачем |
| --- | --- |
| `Setup.cmd`, `Setup-DexNomRuntime.ps1` | Сборка, установка вне checkout, ярлыки, lock `launcher.lock`, повторное использование `game-path.txt` |
| `apps/victory/src/play_launcher.rs`, `fsr_preset.rs`, `native_1440p.rs`, `bin/victory-play.rs`, `bin/victory-warm.rs` | Профили FSR/RT и прогрев шейдеров |
| `crates/victory-hle/src/modules/fidelityfx.rs`, `crates/victory-hle/tests/fidelityfx.rs` | Мост Xbox FidelityFX → PC `amd_fidelityfx_upscaler_dx12.dll` (frame generation явно отказан) |
| `crates/victory-gpu/src/pipeline/ray_tracing.rs` | Выбор пассов: off / full / static BVH / quarantine |
| `crates/victory-shader/src/bvh.rs`, `emit/intersect.rs`, `emit/intersect_tests.rs` | Эмуляция `image_bvh*_intersect_ray` и GPU-тесты |
| `crates/victory-shader/src/emit/mod.rs` (ambient fallback), `emit/packed_mask.rs` | Заливка без RT; README: +40 вариантов шейдеров из-за выбора двух static sampler |
| `crates/victory-gpu/src/texture/ahead.rs`, `tiles.rs` | Очередь upload и sparse mips (`VICTORY_LEVELS_ON_DEMAND`, только tier-2) |
| `crates/victory-gpu/src/host.rs` (`VICTORY_LOCAL_GPU_INPUTS`, `VICTORY_FILL_WORKERS`, `VICTORY_PARALLEL_PRELUDES`, `VICTORY_CAPTURE_READBACKS`) | Локальная VRAM для upload-heap, CPU-воркеры, захват readback |
| `BENCHMARK.md` | Протокол: медиана, p95, dedicated/shared, upload/copy-back, dropped draws |

`README.upstream.md` переносить как статус нельзя: это чужой исторический README.

### 6) Пять отличающих переключателей

1. **`VICTORY_FSR_4K`** (`quality` / `balanced` / `performance` / `0`) вместе с **`VICTORY_FIDELITYFX_DIR`**. Ярлык Quality ставит `quality`. Без DLL апскейлер не поднимается (`apps/victory/src/run.rs`).
2. **`VICTORY_RAY_TRACING`**: `0`, `1` или `static-bvh`. Последний отключает dynamic builder и оставляет traversal/resolve по готовой структуре (`pipeline/ray_tracing.rs`, флаг `--rt-static-bvh`).
3. **`VICTORY_AMBIENT_FALLBACK`**. При `VICTORY_RAY_TRACING=0` (и если fallback не `0`) пиксельные `TL_PS_PBR_MATERIAL_*` / `TL_PS_NoDir_PBR_MATERIAL_*` получают diffuse-пол (`emit/mod.rs`). README включает его в непроверенный NVIDIA-запуск.
4. **`VICTORY_LEVELS_ON_DEMAND=1`** (`--sparse-textures`). Включён в базовом ярлыке; в `tiles.rs` срабатывает только если устройство tier-2.
5. **`VICTORY_LOCAL_GPU_INPUTS=1`** (`--local-gpu-memory`). `host.rs` кладёт CPU-written input в `D3D12_HEAP_TYPE_GPU_UPLOAD`, только если `GPUUploadHeapSupported` и пул L1. В том же базовом ярлыке рядом: `VICTORY_UPLOAD_AHEAD=0`, `VICTORY_CAPTURE_READBACKS=1`, `VICTORY_RT_WRITE_STATS=1`.

Отдельно, не в дефолтном лаунчере: `VICTORY_FILL_WORKERS=4` и `VICTORY_PARALLEL_PRELUDES=1` (`README.md`, «Testing CPU submission workers»; воркеры зажаты 1…6 в `host.rs`).

### 7) Оценки (1–10)

Оценки — сила **доказанной** реализации в этом дереве, не «насколько играбельна GTA».

| Ось | Оценка | Опора |
| --- | ---: | --- |
| Performance claims | **4** | Цифры есть и воспроизводимы по протоколу, но тёплый City с RT — ~1.0–1.3 FPS, p95 ~1.2 с (`README.md`, `BENCHMARK.md`) |
| AMD support | **8** | Единственный измеренный GPU — 7900 XTX; FSR, RT-пересечения, 5 shadow compute и 52 builder pipeline на этой карте |
| NVIDIA support | **2** | README: gameplay untested; отдельного NVIDIA-пути нет, только `--no-rt` + ambient fallback |
| DXIL / shaders | **8** | `BENCHMARK.md`: 25 742 / 25 758 архива; все **2 191** vertex shader прошли DXIL validator; из 56 отказов осталось 15; quad/cube LOD и integer-target blend починены на 7900 XTX. Целиком по игре покрытие не закрыто |
| Memory layer | **6** | Write tracking: wait 2 036 → 95 ms и сравнение 12 793 → 2 655 MB/кадр. README всё ещё ставит copy-back и VRAM в открытую работу; расхождение 1 023 слотов между BENCHMARK и README |
| Diagnostics | **7** | `logs\latest.txt`, warm-лог, readback/RT stats, lighting-trace, WARP 163/0/3, но отдельные GPU-пассы «have not been timed» (`docs/fork-ray-tracing.md`) |
| UX / launcher | **7** | `Setup.cmd`, три ярлыка, `%LOCALAPPDATA%\DexNom Runtime`, контроллер на первом старте. FSR DLL и BCPack-таблицы пользователь приносит сам |
| Docs | **7** | Свой README, BENCHMARK, RT-док, architecture, asset-policy. `README.upstream.md` смешивает чужие статусы; коммит `99f8834` в клоне не лежит |
| Stability claims | **5** | «Most stable tested baseline», ноль dropped draws в одном замере, но чёрные материалы/доки, экспериментальный RT, кадры в секунды, NVIDIA не проверялся |

<!-- agent: 763600f6-f309-4a9d-83d3-584ac3d6fbc4 -->

XCL — отдельный слой совместимости Xbox Series X|S → Windows (в духе Wine/Proton), не форк VIctory. Репозиторий `d:\GTA 6 inD3X\xcl`, upstream `https://github.com/xcl-dev/xcl.git`. Имя GTA VI в репозитории не встречается: «новая» игра везде названа только «A newer retail game».

## 1. Идентичность и происхождение

- Независимый проект. `d:\GTA 6 inD3X\xcl\README.md` прямо пишет: «XCL is an independent project». Дизайн (`d:\GTA 6 inD3X\xcl\docs\specs\2026-11-20-xcl-design.md`, §1 и §4) сравнивает себя с WinDurango и выбирает собственный PE-загрузчик, а не подмену DLL.
- Лицензия: **GPL-2.0-only**. Текст — `d:\GTA 6 inD3X\xcl\LICENSE`. То же в `d:\GTA 6 inD3X\xcl\Cargo.toml` (`license = "GPL-2.0-only"`) и в бейдже README.
- `d:\GTA 6 inD3X\xcl\THIRD_PARTY.md`: WinDurango — только справочник, код не переносился. Из VIctory (GPL-3.0) взят BCPack, и то с разрешения автора от 2026-11-24 на использование внутри XCL под GPL-2.0-only. Части рекомпилятора — из AnyPS5 (тоже GPL-2.0-only).
- Git: **1323** коммита. Корень: `8fa7fa0f`, 2026-11-20, «Initial XCL source and TTPF viewer». HEAD: `b49be1836844fe0b0cdb3211dce3cb7fb4e21ac7`, 2026-11-25, Austin Ayers, **«Merge pull request #2371 from bmjask/perf/offline-compute-pipelines»**, ветка `main` = `origin/main`. Вся история укладывается в 20–25 ноября 2026.

## 2. Заявленный статус игр

Источник таблицы — `d:\GTA 6 inD3X\xcl\README.md` и `d:\GTA 6 inD3X\xcl\assets\readme\status.svg`. Это заявления проекта, не независимый замер.

| Игра | Статус в README | Ограничения, как написано |
|---|---|---|
| Minecraft Preview `Microsoft.MinecraftBeta` 1.18.3064.0 | полностью играбельна | — |
| Unicorn Overlord `SEGAofAmericaInc.Pa253b0c1Y` 1.0.0.6 | полностью играбельна | — |
| Fortnite `436609B6.FortniteClient` 2.0.1461.7919 | работает настолько, насколько игра позволяет без онлайн-сервисов | сама игра online-only |
| XDefiant `Ubisoft.XDefiant-Game` 1.0.0.186 | то же | серверы игры закрыты |
| **A newer retail game** (имя не дано) | оценка **≈ 60 %** | не играбельна |

Цифры по безымянной игре (README и alt-текст `status.svg`):

- ~4 с до первого кадра.
- Стабильные **30 fps** в меню, без падения, меню и настройки; на машине **32 GB** в меню ~**15 GB** commit.
- В 3D-мир заходит «с NVIDIA integration branch» [PR #2057](https://github.com/xcl-dev/xcl/pull/2057): **~5 fps** в мире на **RTX 5090**; **14 fps** в среднем за 5 минут вместе с меню и загрузкой.
- Картинка мира неполная: minimap и другие mesh-пайплайны отклоняются; в мире долго не держится.
- **100 %** шейдеров этого пака переводятся: **26 698** программ RDNA2 (26 503 записей) → HLSL; случайные сэмплы компилируются в DXIL с 0 ошибок (`README.md`, блок Highlights и таблица Shader recompiler).

Железо разработки: README — «developed on AMD RDNA4»; `d:\GTA 6 inD3X\xcl\HANDOFF.md` (шапка, 2026-11-20) называет RX 9070. FSR 4: кадр 1280×720 → 1920×1080 на RX 9070 (`README.md`, Upscaling). Волна 64 на NVIDIA описана отдельно (`d:\GTA 6 inD3X\xcl\docs\wave64-on-wave32.md`): замеры на RTX 5070 Ti и RTX 3090. README не приписывает 5 fps миру на AMD.

`HANDOFF.md` устарел относительно README: там корпус ~24 064 программ и покрытие рекомпилятора 99.1 % на 2026-11-20. Актуальные публичные цифры — в README (26 698 / 26 698).

## 3. Сильные стороны относительно семейства VIctory

Всё ниже — то, что репозиторий сам заявляет и где это лежит. Сравнения «у VIctory этого нет» из этого дерева не следуют.

- **Несколько игр, не один тайтл.** Цель дизайна: «for any Series title, not tailored to one game» (`docs\specs\2026-11-20-xcl-design.md`, §1). В README четыре названных тайтла плюс один безымянный.
- **Тесты.** README: «370+ automated tests», поинструкционные GPU-тесты. В дереве сейчас **1473** атрибута `#[test]` в `*.rs` (это счётчик атрибутов, не прогон). Прогон: `d:\GTA 6 inD3X\xcl\scripts\test.ps1`. Свой «консольный» тайтл: `d:\GTA 6 inD3X\xcl\tests\testtitle`. Данные реальных игр только через `XCL_SAMPLE_*`, в репозиторий не входят.
- **Шейдеры 100 % (заявление по одному retail-паку).** RDNA2 → HLSL → DXIL: VS, PS, CS, mesh/NGG, GS. Код: `d:\GTA 6 inD3X\xcl\crates\xcl\src\gpu\recomp\`.
- **Текстуры.** GFX10 tiling: 909 / 912 текстур архива байт-в-байт, 3 volume LUT «decode smooth» (`README.md`). Код: `d:\GTA 6 inD3X\xcl\crates\xcl\src\gpu\tiling.rs`, `texture.rs`.
- **DirectStorage.** Очереди file и memory, zlib, BCPack для BC1, BC3–BC7. BC2 и hardware swizzle отказаны (`README.md`, `d:\GTA 6 inD3X\xcl\crates\xcl\src\hle\dstorage.rs`, `hle\bcpack\`). BCPack — порт из VIctory, не оригинальная находка XCL (`THIRD_PARTY.md`, шапка `hle\bcpack\mod.rs`).
- **CI.** `d:\GTA 6 inD3X\xcl\.github\workflows\ci.yml`: Windows runner, `windows-2025`, сборка и тесты на каждый push/PR. GPU нет, GPU-тесты пропускаются; e2e тайтла на CI выключен (нет `xgameruntime.dll`, только Basic Render Driver).
- **Документация.** README как руководство, дизайн, direct DXIL, wave64, `THIRD_PARTY.md`, `CONTRIBUTING.md`, `SECURITY.md`. Плюс CLI: `inspect`, `run`, `disasm`, `shaders`, `rpf` (`crates\xcl\src\main.rs`).

Дополнительно, чего README выделяет как проверенное: свои реализации `kernelx`, XGameRuntime (таблица **396** функций GDK — `crates\xcl\src\hle\xgameruntime\gdk_table.rs`), консольные DLL игры на PC (Bink 2, XboxBvhBuilder, `amd_fidelityfx_upscaler_xbox.dll`).

## 4. Слабости и пределы из README

- Только уже распакованные файлы. Нет расшифровки XVC/MSIXVC и обхода DRM (`README.md`, Important; дизайн §2 Non-goals).
- Безымянная новая игра **не играбельна**: неполный мир, отказ mesh-пайплайнов, короткий прогон в 3D, ~5 fps на RTX 5090.
- Fortnite и XDefiant упираются в чужие серверы, не в слой.
- NVIDIA: wave64 compute/geometry/mesh идут двумя половинами wave32 и **медленнее**; wave64 VS/PS, которые читают линии 32–63, **могут всё ещё расходиться** (`README.md`, Building and usage; `docs\wave64-on-wave32.md`).
- GPU без mesh shaders не рисует геометрию и NGG. Ориентир preflight: NVIDIA RTX 20 / GTX 16+, AMD RX 6000+, Intel Arc (`crates\xcl\src\preflight.rs`).
- Windows 10 22H2: встроенный D3D12Core только до SM 6.5, нужен Agility SDK (`README.md`).
- По умолчанию шейдеры идут через DXC (рекомендуется 1.8+). DXC 1.7 раздувает DXIL в 2–2.7 раза и замедляет сборку PSO на NVIDIA в 1.4–2.2 раза (ссылка на issue #156).
- DirectStorage: BC2 и hardware swizzle не делаются.
- Дальние прыжки с входом в середину адресного расчёта остаются косвенными и упираются в лимиты косвенных ветвлений рекомпилятора (`README.md`, конец секции Graphics).
- Огромные PSO (DXIL ≥ 8 MiB без сохранённого blob) не компилируются в проходе `--pipelines`: «tens of minutes and gigabytes».
- `d3d12.presents` считает показы, не картинку. `non_dark_samples` в frame dump **не доказывает** правильный рендер (`README.md`).
- Дизайн (не README, но явный предел): только Windows x64; Xbox One вне скоупа; Xbox Live / онлайн вне скоупа; macOS и Linux не цель (`docs\specs\2026-11-20-xcl-design.md`, §2).
- CI не гоняет GPU и не гоняет игровые данные.

## 5. Что имеет смысл смотреть для «best of» VIctory

**Копировать файлы в GPL-3.0 нельзя.** `THIRD_PARTY.md` прямо относит GPL-3.0 к несовместимым с GPL-2.0-only. Разрешение автора VIctory было в обратную сторону (BCPack → XCL). Обратного разрешения в этом дереве нет. Ниже — ссылки для чтения и самостоятельной реализации, не для вставки кода.

| Путь | Зачем смотреть |
|---|---|
| `d:\GTA 6 inD3X\xcl\crates\xcl\src\gpu\dxil\` и `docs\specs\2026-11-24-direct-dxil.md` | Свой эмиттер DXIL без HLSL/DXC: bitstream, LLVM 3.7 module, контейнер, SSA, per-lane. Спека пишет, что код VIctory не читался и не копировался. По умолчанию рантайм всё ещё на HLSL (`crates\xcl\src\shaders.rs`: «the HLSL path the runtime uses by default»). Флаг `XCL_DIRECT_DXIL=1` / `=all`. На 2026-11-24 фазы 4–6 частичные, покрытие корпуса direct-пути «not measured yet». |
| `d:\GTA 6 inD3X\xcl\docs\wave64-on-wave32.md`, `crates\xcl\src\gpu\recomp\x64_masks.rs`, `upper_lanes.rs` | Как прогнать консольный wave64 на GPU с `WaveLaneCountMax == 32`, с обменом масок между половинами. |
| `d:\GTA 6 inD3X\xcl\crates\xcl\src\gpu\uma.rs` | Общая память CPU/GPU через `OpenExistingHeapFromAddress`, окна по 4 GiB (измерено: ровно 4 GiB отклоняется, 4095 MiB проходит), до 16 окон (`XCL_UMA_WINDOWS`). README: до 16 GB, GPU-тесты load/store/atomics между окнами. |
| `d:\GTA 6 inD3X\xcl\crates\xcl\src\gpu\tiling.rs`, `tiling_tables.rs`, `texture.rs` | Раскладка GFX10 и проверка 909/912. Таблицы сгенерированы из MIT addrlib (`scripts\gen_tiling.py`). Безопасный путь — перегенерировать из Mesa, не копировать rust-файл из GPL-2.0 дерева. |
| `d:\GTA 6 inD3X\xcl\crates\xcl\src\gpu\xbox.rs`, `rdna2.rs`, `rdna2_xbox.rs`, `pack.rs` | Контейнер XDAT/XBCH/FSSM и декодер RDNA2 плюс консольные опкоды, которых нет в позднем gfx10.3. ISA-таблицы — MIT AMD (`scripts\gen_rdna2.py`); снова лучше генерировать заново. |
| `d:\GTA 6 inD3X\xcl\crates\xcl\src\gpu\bvh.rs` | Формат узлов RDNA2 BVH и эмуляция `image_bvh_intersect_ray`. README: BLAS/TLAS строит консольный XboxBvhBuilder на PC GPU. |
| `d:\GTA 6 inD3X\xcl\crates\xcl\src\hle\d3d12x\pso_async.rs`, `standin.rs` | Неблокирующий PSO: заглушка сразу, сборка в фоне. |
| `d:\GTA 6 inD3X\xcl\crates\xcl\src\hle\d3d12x\sparse.rs`, `vram.rs`, `title_textures.rs` | Sparse VRAM и стриминг текстур тайтла в общую память. |
| `d:\GTA 6 inD3X\xcl\crates\xcl\src\hle\d3d12x\dred.rs`, `report.rs`, `preflight.rs` | DRED с хешами консольных шейдеров (`XCL_DRED=1`); `report.json`; проверка SM 6.6 / mesh / ширины волны до старта. |
| `d:\GTA 6 inD3X\xcl\crates\xcl\src\loader.rs`, `pe.rs`, `tls.rs`, `eh.rs`, `resolver.rs` | Свой загрузчик PE, TLS, исключения, маршрутизация импортов HLE / Windows / stub. Это другая архитектура, чем подмена DLL. |
| `d:\GTA 6 inD3X\xcl\crates\xcl\src\hle\dstorage\parallel.rs` | Параллельная CPU-распаковка zlib (`XCL_DSTORAGE_PARALLEL_DECOMPRESS=1`). |
| `d:\GTA 6 inD3X\xcl\tests\testtitle`, `crates\xcl\src\gpu\recomp\tests.rs`, `.github\workflows\ci.yml` | Каркас тестов и CI без игровых данных. |
| `d:\GTA 6 inD3X\xcl\hle\bcpack\` | Обратно тащить не нужно: это порт из VIctory. |

`hle\xma2\` — порт FFmpeg (LGPL-2.1+). Для GPL-3.0 проекта это отдельный лицензионный вопрос, не «просто взять из XCL».

## 6. Отличающие инженерные идеи

Их можно переизобрести. Вставлять исходники XCL в GPL-3.0-работу нельзя, пока авторы XCL не перелицензируют эти файлы.

1. **Нет эмуляции CPU.** Игровой x64 идёт нативно; подменяются только консольные библиотеки (`README.md`, дизайн §4, выбор B — свой загрузчик, чтобы дыры в API не останавливали старт и попадали в отчёт).
2. **Два бэкенда шейдеров.** Боевой путь — RDNA2 → HLSL → DXC с дисковым кэшем. Второй — прямой DXIL за флагом, с откатом на HLSL (`gpu\dxil\kernel.rs`, спека direct-dxil).
3. **Wave64 на wave32** как две половины одной группы с обменом ballot/readlane, а не отказ PSO (`docs\wave64-on-wave32.md`). На AMD с wave64 этот путь не генерируется.
4. **Память окнами < 4 GiB**, выровненными на 4 GiB, GPU открывает те же страницы, шейдер считает окно из старших бит адреса (`gpu\uma.rs`).
5. **Консольные DLL как есть:** Bink, BVH-builder и FSR 4 исполняются их собственным кодом, слой даёт D3D12.X и память (`README.md`, Graphics).
6. **Диагностика как продукт:** `report.json` на каждый запуск, `XCL_ACTIVITY`, дамп потоков, первые 32 AV, трасса импортов и D3D12.X, DRED по хешам шейдеров (`README.md`, раздел Switches).
7. **Игровой каталог только для чтения.** Запись уходит в overlay `%LOCALAPPDATA%\XCL\<title>\` (дизайн §2 Anti-goals, README).
8. **Офлайн-прогрев PSO.** `xcl shaders --precompile --pipelines`, в том числе `--used-only`; HEAD как раз про offline compute pipelines (сообщение коммита #2371).

## 7. Оценки 1–10

Шкала — насколько сильна эта область по документам и коду этого репозитория, не «насколько высок FPS».

| Ось | Оценка | Почему |
|---|---|---|
| Заявления о производительности | **4** | Меню 30 fps и ~4 с до кадра — конкретные цифры. Мир безымянной игры ~5 fps на RTX 5090 и сам README называет её неиграбельной. У четырёх названных игр FPS нет. |
| AMD | **8** | Разработка на RDNA4 / RX 9070, нативный wave64, FSR 4 прогнан на RX 9070. Нужны mesh shaders (RX 6000+). Широкой таблицы FPS по картам AMD в репозитории нет (внешние результаты — issue #42). |
| NVIDIA | **6** | Реальный путь wave32, замеры на 5070 Ti, 3090 и 5090, DRED под драйвером 621.40 (`dred.rs`). Медленнее wave64; VS/PS могут расходиться; вход в 3D безымянной игры README привязывает к ветке PR #2057, не к «любой NVIDIA». |
| DXIL / шейдеры | **8** | Заявлено 26 698/26 698 → HLSL и 0 ошибок DXC на выборке, плюс поинструкционные GPU-тесты. Прямой DXIL есть, но не по умолчанию, и спека от 2026-11-24 ещё не считает покрытие корпуса измеренным. |
| Слой памяти | **8** | Общая память до 16 GB окнами, sparse VRAM, бюджет из `MicrosoftGame.config`, GPU-тесты через окна. Жёсткий потолок кучи D3D12 ~4095 MiB на окно. |
| Диагностика | **9** | `report.json`, preflight, activity, трассы, DRED, frame dump с явной оговоркой, что тёмные/светлые сэмплы не доказывают картинку. Почти всё выключено по умолчанию. |
| UX / лаунчер | **5** | CLI и маленькое меню «Choose a game / Run again», геймпад, DualShock 4, клавиатура как геймпад, `xcl.toml`. Это инструмент разработчика, не оболочка. |
| Документация | **8** | README подробный и честный про пределы. Есть дизайн, direct DXIL, wave64, лицензии. `HANDOFF.md` — журнал сессии от 2026-11-20 и расходится с README. |
| Заявления о стабильности | **6** | Четыре игры заявлены играбельными или рабочими офлайн. Безымянная: меню «without a crash», в 3D «does not keep running there for long». Общей гарантии стабильности нет. |
| Зрелость как мульти-игрового слоя | **7** | Архитектура общая, четыре издателя в таблице README, свой test title и CI. Самый тяжёлый описанный тайтл — оценка 60 % и неиграбелен; матрицы совместимости шире этой таблицы в репозитории нет. |

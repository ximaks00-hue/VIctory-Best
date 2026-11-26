<!-- agent: 39c219ed-f2e3-4ec8-8f38-64b1416694f6 -->

Это оригинальный upstream **Marvisak/VIctory**: `origin` указывает на `https://github.com/Marvisak/VIctory.git`, ветка `main` совпадает с `origin/main`. Ниже только то, что есть в `d:\GTA 6 inD3X\Marvisak-VIctory`.

## 1. Identity & lineage

| | |
|---|---|
| Upstream | Да. Единственный remote — `origin` → `https://github.com/Marvisak/VIctory.git` (fetch и push). |
| Ветка | `main` = `origin/main` |
| Коммиты | **692** (`git rev-list --count HEAD`) |
| HEAD | `63bcca43c6a00a758510398fa43096ce7e4f7df0` |
| Сообщение | `update readme` |
| Автор / дата | Marvis (`marvis@noreply.invalid`), 2026-11-26 00:27:42 +0100 |
| Версия workspace | `0.1.0`, edition 2024, Rust `1.98.1` (`Cargo.toml`, `rust-toolchain.toml`) |
| Лицензия | GPL-3.0-or-later (`README.md`, `Cargo.toml`) |

Пять последних коммитов: `update readme`; GPU depth bounds (#158); null shader view; decode f16 inline constants (#2493); straddling memory writes (#2484).

## 2. Заявленный статус, FPS, железо

Источник: `README.md`, блок **Status (2026-11-25)**.

Цитаты:

- «**Not playable yet, because of the framerate: about 1 frame per second in the world.**»
- Меню: «works, 30 fps».
- Интро-катсцена: «plays at about 1 fps (0.9-1.0 s a frame, warm cache, quiet machine)».
- Пролог: «reached; the graphics are fully displayed, at about 1 fps».
- Железо: «Tested on one machine: Windows 11, AMD RX 6700 XT (12 GB).»
- Память: «A run in the world takes about 33 GB of Windows commit (RAM plus paging file) and about 10 GB of video memory. The tested machine has 32 GB of RAM and a commit limit of about 80 GB.»
- Требования: «Windows 10/11 x64, a CPU with AVX2, a Direct3D 12 GPU with shader model 6.6 (and mesh shaders for the world)».
- Кэш шейдеров: «about 1.3 GB»; пайплайны: «about 27,000 pipelines, 4 MB».
- Series S: «about 1 s a frame» с PC-апскейлером FidelityFX.

В README нет второй видеокарты и нет слова NVIDIA.

## 3. Сильные стороны как базовый проект

Таблица подсистем в `README.md` закрывает весь рантайм и у каждой строки есть колонки Today / Needs:

| Subsystem | Today (сжато по README) | Needs |
|-----------|-------------------------|--------|
| Loader | exe и DLL в процессе, `crashes.log` | — |
| Runtime services | офлайн-пользователь, лицензии, пакеты, сейвы, текстовый диалог | речь молчит; диалог и relaunch не проверены вживую |
| Network | офлайн по замыслу | — |
| Files and streaming | архивы, zlib и BCPack параллельно | загрузка упирается в записи в память тайтла |
| Input | XInput, клавиатура, клавиатура как геймпад | trigger rumble |
| Audio | меню, видео, загрузка; XMA и Opus | reverb молчит; Opus не сверен с тайтлом |
| GPU: menus | D3D12, копируется только изменённая память тайтла | дрейф кадра на одном экране в release |
| GPU: world | меши, indirect, bindless heap, память по адресу, depth из compute, очереди, текстуры по первому чтению, пайплайны на диске, depth bounds (синтетика) | RT-структуры не строятся; ~1 с/кадр; нет real queries, HDR, scaling |
| Shaders | GFX→DXIL, AOT или first use. Меню: все. Мир: все, кроме менее 300 из **24 387** | 195 merged geometry + менее 100 прочих; FMA как у хоста; часть compute хочет 64-lane waves |
| Textures | tiled layouts и detile режимов тайтла | metadata planes render target |
| Series S mode | меню, загрузка, мир с PC-апскейлером | 6 проходов своих DLL не переведены |

`docs/architecture.md` (108 строк) фиксирует поток: файлы пользователя → `victory-pipeline` / `victory-game` → кэш → `victory-loader` → нативный x86-64 → `victory-hle` → `victory-gpu` → host D3D12 → `victory-shader`. Там же: всё, кроме `victory-game`, платформенное и тестируется на любом Xbox Series title. Импорт резолвится в четыре шага (свой HLE, host policy, DLL тайтла, stub `trap|zero`).

`docs/asset-policy.md`: в репозитории нет ассетов игры; исключение — `crates/victory-formats/src/bcpack-tables.bin` (~78 KB), проверка `cargo xtask policy`.

## 4. Слабости и известные проблемы (README)

- Мир и пролог около **1 fps** (0.9–1.0 с на кадр при тёплом кэше); из‑за этого «Not playable yet».
- В катсцене нет ray-traced shadows и indirect light и local-light shadow mask; в части кадров розовая полоса на ближних телах и stand-in голова у второстепенного персонажа на несколько кадров.
- Титры катсцены садятся на другие шоты, чем на консоли: титры по числу кадров, шоты по часам.
- Предупреждение: раньше вход в мир вешал GPU и Windows сбрасывал драйвер. Последние прогоны по несколько минут в мире этого не сделали, «but it is not ruled out»; прогон может кончиться GPU fault (`crashes.log`). `VICTORY_D3D12_WARP=1` слишком медленный, чтобы дойти до мира за минуты.
- Ошибка 1455 — нехватка commit; нужен pagefile.
- Речь молчит; reverb молчит; trigger rumble нет; frame pacing меню плывёт на одном экране в release.
- Draws непереведённых шейдеров отбрасываются. Real queries, HDR и scaling отсутствуют.
- Часть compute требует GPU с **64-lane waves**. FMA следует хост-GPU.
- Свой Series S upscaler рисует неверно: шесть проходов не переведены.
- `victory-gpu` в `crates/victory-gpu/src/lib.rs` всё ещё помечает swap chain как planned: «`present` (swap chain)».
- `crates/victory-hle/src/modules/mod.rs` помечает planned: `file`, `thread`, `xaudio2`, `xstore` stubs (часть соседних модулей при этом уже есть в дереве: `files`, `xstore`, `audio`).

## 5. Активы, которые стоит держать как фундамент

Документы:

- `README.md` — статус, таблица подсистем, CLI, диагностика.
- `docs/architecture.md` — карта крейтов, резолв импортов, конвейер шейдеров (SSA → снятие EXEC → range → resource/waterfall → `victory translate`).
- `docs/asset-policy.md` и `xtask` — запрет игровых данных в git.
- `victory.example.toml` — пути вне репозитория.

Крейты (`Cargo.toml` members = `crates/*`, `apps/*`, `xtask`):

| Путь | Роль по `docs/architecture.md` |
|------|--------------------------------|
| `crates/victory-core` | конфиг, asset-policy, логи |
| `crates/victory-pe` | PE32+ и import lib, только чтение |
| `crates/victory-loader` | prepare, map, bind, старт, TLS, crash `module+rva` |
| `crates/victory-hle` | консольные API и host pass-through |
| `crates/victory-gpu` | D3D12.X → host D3D12, память, очереди, пайплайны |
| `crates/victory-shader` | DXBC/DXIL + GFX10 → хост-шейдеры (`crates/victory-shader/src/lib.rs`, `gfx10/`) |
| `crates/victory-formats` | тайлинг текстур, BCPack, аудиокодеки |
| `crates/victory-pipeline` | конвертер и content-addressed cache |
| `crates/victory-game` | только GTA VI: контейнеры, build id, патчи |
| `apps/victory` | CLI: inspect, census, translate, run, config |
| `xtask` | policy и git hooks |
| `tests/fixtures/hle-probe` | стенд-ин тайтла для тестов лоадера |

Память GPU, как контракт в коде: `crates/victory-gpu/src/memory.rs` (таблица страниц 64 KiB ниже 2^40, SRV/UAV пары, copy-back) и `crates/victory-gpu/src/watch.rs` (копировать только изменённые страницы).

Диагностический профиль `diag` и feature `diagnostics` описаны в `README.md` и `apps/victory/Cargo.toml` (`VICTORY_D3D12_DRED`, `VICTORY_GPU_TIMING`, `VICTORY_CAPTURE`, `VICTORY_SHADER_LOOP_LIMIT`, WARP и др.).

## 6. На чём обычно стоят форки

В этом дереве нет списка форков и нет описания downstream. Документированные швы, от которых ответвляются:

- Платформа отделена от игры: «Everything except `victory-game` is platform-level» (`docs/architecture.md`). Игровые форматы, build identities и хуки живут в `crates/victory-game`.
- Новый консольный API добавляется функцией `extern "system"` и `hle_export!`; пробелы смотрит `victory census` (`crates/victory-hle/src/modules/mod.rs`).
- Прогрев без изменения рантайма: `victory translate --cache` и `--pipelines` пишут тот же кэш и ту же pipeline library, что ищет прогон (`docs/architecture.md`, `README.md`).
- Поведение непереведённых импортов: `victory run --unimplemented trap|zero`, `--console series-x|series-s`.
- Отладка без смены релизного бинарника: профиль `diag` и переменные из раздела Debugging в `README.md`.
- UX в upstream — командная строка `apps/victory`, не отдельный лаунчер. Окно, подпись с FPS, `VICTORY_WINDOW_MAX`, клавиатура как геймпад — всё в `README.md`.

## 7. Оценки 1–10

Оценка — насколько сильно это заявлено и подтверждено **этим** репозиторием, не прогноз по другим машинам.

| Критерий | Оценка | Опора |
|----------|--------|--------|
| Performance claims | **2** | Мир и пролог ~1 fps (0.9–1.0 с/кадр); меню 30 fps; «Not playable yet» (`README.md`). Цифры конкретные, играбельной скорости мира нет. |
| AMD support | **7** | Единственный опубликованный прогон: Windows 11, RX 6700 XT 12 GB. Транслятор — GFX10 / RDNA (`crates/victory-shader/src/gfx10/`). FidelityFX — штатный путь Series S. Одна карта, depth bounds помечены как synthetic tests. |
| NVIDIA support | **3** | В README NVIDIA нет. Хост — любой D3D12 SM 6.6 с mesh shaders. В коде есть обходы драйвера NVIDIA (`fract` / `minNum` и `fcmp one` в `crates/victory-shader/src/emit/lower.rs`). README: часть compute нуждается в 64-lane waves — для wave32 это прямой пробел, без отдельного прогона. |
| DXIL/shaders | **7** | Полный путь DXBC → Xbox DXIL extras → GFX10 → host DXIL (`crates/victory-shader/src/lib.rs`). Мир: все, кроме <300 из 24 387; дыры — 195 merged geometry и <100 прочих (`README.md`). |
| Memory layer | **6** | Страницы 64 KiB, copy-back, трекинг изменений (`memory.rs`, `watch.rs`). До пролога доходит. Цена: ~33 GB commit и ~10 GB VRAM; загрузка ограничена записями в память тайтла; кадр мира ~1 с. |
| Diagnostics | **9** | Отдельный профиль `diag`, `crashes.log` в любом билде, DRED, GBV, WARP, захват кадров, тайминг списков, лимит циклов шейдера, poke/watch (`README.md`). В обычном release отладочных переключателей нет. |
| UX/launcher | **4** | CLI `victory` (inspect, census, translate, run, config), `victory.toml`, подпись окна с FPS, лимит окна, клавиатура-геймпад. Графического лаунчера в дереве нет. |
| Docs | **7** | README с датой, таблицей стадий и таблицей подсистем; короткий, но точный `docs/architecture.md`; `docs/asset-policy.md`. Это карта, не полный справочник по каждому модулю GPU. |
| Stability claims | **4** | Бут, меню, загрузка ~минута, катсцена и пролог достигнуты. README прямо оставляет TDR/зависание GPU и `crashes.log` по GPU fault; визуальные дыры (розовая полоса, stand-in голова, нет RT). |

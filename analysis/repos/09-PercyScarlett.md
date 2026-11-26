<!-- agent: PercyScarlett donor study -->

# PercyScarlett — отчёт по репозиторию

Источник: только `d:\GTA 6 inD3X\PercyScarlett` (origin `https://github.com/rpatty-dev/PercyScarlett`). HEAD = `e44c465e47ab5b29ca87777cd00875e2ae0d8c0d` («README: fix path»). Shallow clone: **1** видимый коммит. Сравнение уникальных дельт — против `VIctory-Best/engine` (NVIDIA) и `VIctory-Best/engine-amd` (AMD), плюс сверка с локальным `d:\GTA 6 inD3X\ScarlettPort` (кредит stretch).

## 1. Идентичность и происхождение

Rust translation layer: незашифрованные Xbox Series X|S (Scarlett) GDK-тайтлы на Windows 10/11 x64. Код тайтла x86-64 идёт as-is; PercyScarlett мапит его in-process и даёт консольные куски (D3D12.X, XMem, runtime, input, audio, storage, networking).

| | |
|---|---|
| Версия пакета | **1.0.0** (`Cargo.toml`) |
| HEAD | `e44c465` |
| Origin | `https://github.com/rpatty-dev/PercyScarlett` |
| Корень / shell / GUI / shim-крейты | **GPL-2.0-only** (`LICENSE`, корневой `Cargo.toml` `license = "GPL-2.0-only"`) |
| `runtime/victory` | **GPL-3.0-or-later** (`runtime/victory/Cargo.toml`, `runtime/victory/LICENSE`) |
| `PercyPort/` | отдельный ранний слой, **GPL-3.0-or-later** (устаревший статус «мир чёрный») |

Линия `runtime/victory` по `CREDITS.md` / README:

1. **VIctory** (Marvisak) — runtime, RDNA2→DXIL, D3D12.
2. **victory-fork** (fxceless) — скорость, levels-on-demand, фиксы TheBig6.
3. **ScarlettPort** (zigzagboi1) — **перехват upscale dispatch и stretch-pass**, закрывший чёрный мир на профиле Series S.
4. Справка: XCL (контейнер FSR 4 / форматы Series S); OpenScarlett (XCurl offline, MIT); xcl bottom-of-pipe (GPL-2.0) в shell-крейтах.

Свои изменения поверх (CREDITS, дословно): Series S overlay plane blend + полное описание plane; hold watchdog; логирование сбоев DirectStorage; `VICTORY_PIPELINE_WORKERS`; диагностика texture memory / page-view; `VICTORY_DESER_DUMP`; скрипт и гайд пролога.

**Лицензионный запрет для Best:** корневой Percy (GUI `percyscarlett`, `src/pe_loader.rs`, `crates/d3d12_xs` и соседние shim-крейты) — **GPL-2.0-only**. Копировать shell/loader/GUI в Best (GPL-3 продукт) **нельзя**. Идеи/UX/docs — только rewrite. Хирургические порты — **только** из `runtime/victory` (GPL-3.0-or-later) с кредитом, как у прочих форков VIctory.

## 2. Заявленный статус, FPS, железо (цитаты README / PROLOGUE / CHANGELOG)

### TheBig6 😉 (v1.0.0, 2026-11-25)

> «v1.0: TheBig6 😉 reaches its opening prison scene, lit and textured, on an 8 GB card.»

| Профиль | Скорость (RTX 2060 SUPER 8 GB) | Заметки |
|---|---|---|
| Series S (default) | **~2–3 fps** | lit world, влезает в 8 GB |
| Series X | **~1 fps** | больше VRAM; spill в system RAM на 8 GB |

Железо гайда (`docs/PROLOGUE.md`): Windows 10/11, D3D12 GPU **8 GB VRAM**, тест: **RTX 2060 SUPER 8 GB**, **16 GB RAM**. Скрипт: `VICTORY_LEVELS_ON_DEMAND=1` (~3 GB меньше VRAM).

Чёрный мир Series S: игра апскейлит 720p→1080p консольным AMD FSR 4; пайплайны из `DeserializeComputePipelineStateX` без PC-эквивалента. Фикс: takeover `ffxDispatch` → plain stretch цветового входа.

Известные проблемы (README / CHANGELOG): затенённые зоны и интерьеры слишком тёмные (RT off; wave64 на NVIDIA не идут); скорость «far from playable».

### Minecraft (Scarlett build) — proof слоя

- Меню: «several hundred FPS».
- In-world: **~45–50 FPS** на RTX 2060 SUPER (до v0.9 VRAM mirror; верификация mirror «in progress»).
- ~половина запусков: intermittent heap corruption на asset load.

### PercyPort (вложенный, 2026-11-23)

Отдельный рантайм: «Not playable yet»; мир чёрный / device lost; тест на **RX 6700 XT**. Не путать со статусом v1.0 `runtime/victory`.

### ScarlettPort credit (сверка с локальным деревом)

Percy прямо пишет: stretch из ScarlettPort. Заголовок `stretch.rs`:

> «from ScarlettPort's `over.rs`, GPL-3.0, same fork base»

В локальном `ScarlettPort/engine` **нет** `stretch.rs`, `ffx.rs`, `over.rs`; `OWN_UPSCALER` / `NO_WATCHDOG` выставляются скриптами/лаунчером, а `docs/RUNTIMES.md` ссылается на несуществующий `victory-loader/src/hooks.rs`. ScarlettPort README: FSR upscaler «📋 planned»; STATUS меряет ~4 fps на RTX 3060 с `SCARLETT_OWN_UPSCALER=1`.

**Вывод:** идея/происхождение stretch — ScarlettPort; **конкретные файлы takeover+stretch в доступном дереве — у Percy**. Портить Best из Percy `runtime/victory` с кредитом ScarlettPort+Percy; параллельно искать `over.rs` у агента ScarlettPort. Не считать Percy автором алгоритма — он wrapper/интегратор.

## 3. Уникальные сильные стороны (относительно Best engines)

Проверено grep’ом по `engine` / `engine-amd`: символов `upscale_stretch`, `modules/ffx`, `VICTORY_DESER_DUMP`, `hold_watchdog` **нет**.

| Символ / путь | Зачем |
|---|---|
| `runtime/victory/crates/victory-hle/src/modules/ffx.rs` (`dispatch`, `set_real_dispatch`, `LOADER`, layout-тесты `Upscale`) | Перехват `ffxDispatch` из `amd_fidelityfx_loader_xbox.dll`; upscale → stretch, остальное → real DLL |
| `runtime/victory/crates/victory-gpu/src/stretch.rs` (`record_stretch`, HLSL `stretch`) | Bilinear compute stretch вместо FSR4; кредит ScarlettPort `over.rs` |
| `runtime/victory/crates/victory-gpu/src/list.rs` → `upscale_stretch` | Запись stretch в title command list + `host_written` |
| `runtime/victory/apps/victory/src/run.rs` → `TakeDispatch` + `hold_watchdog` | Binding `ffxDispatch` на HLE; hold stall-watchdog тайтла (RVA `0x2214a90` / flag `0x71b6330`, opt-out `VICTORY_WATCHDOG`) |
| `runtime/victory/crates/victory-gpu/src/host.rs` → `Blend` / `BLEND_HLSL` + `present(..., overlay)` | Premultiplied overlay plane (UI/movies) поверх game plane на Series S |
| `runtime/victory/crates/victory-gpu/src/queue.rs` present: `planes > 1` → second plane | Полный путь двух plane’ов в present |
| `runtime/victory/crates/victory-gpu/src/device.rs` → `VICTORY_DESER_DUMP` | Дамп 4 blob’ов console compute description (packet/meta/cs/csmeta) для slot `0x218` |
| `scripts/play-prologue.ps1` + `docs/PROLOGUE.md` | Series S default, Agility SDK fetch, `LEVELS_ON_DEMAND`, гайд 8 GB → prison |

Уже есть в Best (не «уникально Percy»):

- `VICTORY_LEVELS_ON_DEMAND` — в `scripts/play-best.ps1` (Residency).
- `VICTORY_PIPELINE_WORKERS` — в `engine-amd/.../pipeline/make.rs` (NVIDIA Best — проверить при порте, если понадобится).
- Логи `dstorage: opening a file failed` с `path` — уже в обоих Best engines.
- Overlay present / `compose` — **уже в `engine-amd`** (`present_planes`, `overlay_resource`); **нет** в Best NVIDIA `host::present` (только одна текстура).
- DexNom FSR HLE на AMD (`fsr_preset.rs` / `prepare_fsr_4k`) — **другая** задача (Series X quality modes в image), не замена console FSR4 dispatch на Series S.

## 4. Слабости и шум

- **2–3 fps** на 2060 SUPER — proof картинки, не playable bar Best.
- Тёмные shaded/interiors; wave64 NVIDIA; RT off.
- Minecraft heap corruption ~50% запусков — про shim-стек, не про victory.
- `docs/TheBig6.md` — bring-up / PE scan / stub plan v0.9; многое уже поглощено линией VIctory.
- `PercyPort/` — чёрный мир, device hang warning; устаревший относительно v1.0.
- Корневой GUI/Library/Register/`crates/*` (кроме victory) — GPL-2 noise для Best.
- ScarlettPort docs про `OWN_UPSCALER` в этом snapshot’е **рассинхрон** с кодом; не опираться на env-флаги Scarlett без файлов.
- `hold_watchdog` завязан на конкретные RVA билда тайтла — хрупко при смене exe.

## 5. Ранжированные кандидаты на порт в Best

Только `runtime/victory` (GPL-3). Engines не менялись в этом исследовании.

| Rank | Что | Откуда (Percy) | Куда в Best | Движок | Риск | Лицензия |
|---:|---|---|---|---|---|---|
| **1** | Series S FSR4 → stretch (чёрный мир) | `crates/victory-hle/src/modules/ffx.rs`; `crates/victory-gpu/src/stretch.rs`; `list::upscale_stretch`; wiring `apps/victory/src/run.rs` (`TakeDispatch`, `set_real_dispatch`) | зеркальные пути в `engine` и `engine-amd` (+ mod в `victory-hle` modules) | **оба**, приоритет **NVIDIA** (gap Series S black) и AMD Series S без рабочего console FSR4 | Средний: layout FFX API + replay list state; тесты layout уже в Percy `ffx::tests` | GPL-3 runtime; кредит ScarlettPort + Percy |
| **2** | Overlay plane blend на present | `victory-gpu/src/host.rs` (`Blend`, `BLEND_HLSL`); `queue.rs` second plane | `engine/crates/victory-gpu` (`present` сейчас без overlay) | **`engine` (NVIDIA)**; AMD уже имеет `present_planes` / compose — сверить и не дублировать | Низкий–средний: alpha blend / format; AMD-путь как референс | GPL-3 |
| **3** | Title stall watchdog hold | `apps/victory/src/run.rs` → `hold_watchdog` | `apps/victory/src/run.rs` обоих engines; альтернатива — обобщить через существующий `VICTORY_POKE` (AMD) / политику как `NO_WATCHDOG` | оба (first-run pipeline builds) | Высокий по хрупкости RVA; низкий объём кода | GPL-3 |
| 4 | `VICTORY_DESER_DUMP` | `victory-gpu/src/device.rs` (~slot `0x218`) | оба `device.rs` | оба (диагностика FSR/console PSO) | Низкий | GPL-3 |
| 5 | Prologue UX (Series S default на 8 GB, Agility fetch, switches table) | `scripts/play-prologue.ps1`, `docs/PROLOGUE.md` | **rewrite** в `scripts/Play.ps1` / docs Best — не копировать PS1 | product scripts | Низкий | **GPL-2 shell — только идеи** |

Предпочтительный порядок внедрения: (1) stretch+ffx с unit-тестами layout → ручной Series S present на 8 GB; (2) NVIDIA overlay, если UI/movies режутся; (3) watchdog через POKE или hold с проверкой CODE bytes.

## 6. Что игнорировать

- Весь корневой workspace GPL-2: `src/`, `crates/d3d12_xs`, `xgameruntime`, GUI eframe, `percyscarlett.exe`, identity overlay / wdapp Register.
- `PercyPort/` как актуальный донор картинки мира (чёрный / device lost).
- `docs/TheBig6.md` как план «что ещё шимить» — устарело относительно VIctory линии.
- Слепое `git apply` всего `runtime/victory` — Best уже поглотил cool_fox / kelvaroq / victory-fork / VItoriaBr / Marvisak / DexNom FSR HLE; нужны только дельты выше.
- Env `SCARLETT_OWN_UPSCALER` из ScarlettPort без нахождения реализации — не порт.
- DirectStorage «name the file» как уникальный порт — уже в Best.
- Minecraft proof / XCurl / GameInput virtual pad — вне gap Best (Series S GTA world).

## 7. Главные отличия (сжато)

1. Единственный в сравнении с Best **рабочий** путь: console FSR4 dispatch → colour stretch → lit Series S world на 8 GB (prison scene).
2. Percy **не изобретатель** stretch: обёртка ScarlettPort (`over.rs`); в локальном ScarlettPort исходника нет — портный артефакт = Percy `runtime/victory`.
3. Overlay blend: Percy и Best AMD; Best NVIDIA отстаёт.
4. Product UX Percy: Series S **default**; Best: Series X default, `-SeriesS` opt-in — идеи гайда 8 GB полезны, код скрипта не копировать.
5. Shell GPL-2 vs runtime GPL-3 — жёсткая граница порта.

## 8. Оценки (1–10)

Оценки — сила **доказательств и полезности для Best**, не маркетинг.

| Ось | Оценка | Опора |
|---|---:|---|
| Performance claims | **3** | 2–3 fps / 1 fps на 2060 SUPER; нет A/B таблиц как у kelvaroq |
| Series S / 8 GB picture | **8** | Явный фикс FSR4→stretch + гайд prison lit/textured; закрывает известный gap Best |
| AMD support | **4** | Победа заявлена на NVIDIA 8 GB; runtime общий, AMD не измерен в Percy docs |
| NVIDIA support | **7** | Основной стенд 2060 SUPER; Minecraft + TheBig6 |
| DXIL / FSR HLE | **7** | Конкретные `ffx`+`stretch`+тесты layout; не полный FSR4 (в отличие от XCL translate) |
| Diagnostics | **6** | `DESER_DUMP`, plane logs, texture listing; DStorage path уже везде |
| UX / prologue script | **7** | Чёткий play-prologue; GPL-2 — только rewrite |
| Docs | **7** | PROLOGUE / CREDITS / CHANGELOG ясные; TheBig6.md шумный |
| Stability claims | **4** | Prison reached; watchdog hold; Minecraft heap flake; dark interiors |
| License cleanliness for Best | **5** | Runtime OK (GPL-3); корень GPL-2 легко перепутать при слепом копировании |

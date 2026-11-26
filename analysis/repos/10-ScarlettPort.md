<!-- agent: scarlettport-donor-study -->

# ScarlettPort — отчёт по репозиторию

Источник: только `d:\GTA 6 inD3X\ScarlettPort` (origin `https://github.com/ZigZagBoi1/ScarlettPort`). Кросс-проверка Series S stretch: `PercyScarlett` (кредитует ScarlettPort). Движки Best **не менялись**.

## 1. Идентичность и происхождение

| | |
|---|---|
| Путь | `d:\GTA 6 inD3X\ScarlettPort` |
| Origin | `https://github.com/ZigZagBoi1/ScarlettPort` |
| HEAD | `424fc91900d83bb013160669201b2eab15f80a3b` (`424fc91`) |
| Сообщение HEAD | «Engine 0.4.6: new renderer base for the full picture; launcher 0.4.6» |
| Глубина git | **shallow, 1 коммит** — история форка в этом клоне недоступна |
| Лицензия | `engine/` **GPL-3.0-or-later**; `runtime/xcl/` **GPL-2.0-only** (только reference); scripts/docs/patches — GPL-3 |

Линейка (`CREDITS.md`, `engine/UPSTREAM.md`): VIctory → fxceless/victory-fork `main` @ `4e17478` → VIcky / AnyXboxX / victory-amd + community PR → собственные ScarlettPort-слои. С 0.4.5 runtime — first-class дерево `engine/` (не patch stack); бинарь `scarlett.exe`, алиасы `SCARLETT_*` → `VICTORY_*`.

Состав: `engine/` (World), `launcher/` (Rust + egui), `runtime/xcl/` (Classic, отдельная программа), `patches/xcl-stack.patch`, `scripts/`, `docs/`.

## 2. Заявленный статус, FPS, железо

Цитаты README / `docs/STATUS.md` (стенд: Windows 10, **RTX 3060 12 GB**, Ryzen 5 5600X / 32 GB, **Series S** profile):

- Прогресс «65%»: boots → menus → world → lit world → gameplay (~5 fps) → shadowed 🔨 → playable ⏳.
- **0.4.3+ мир:** ~**5.4 fps** walking/turning (median **184 ms**, p95 **197**, p99 **207**); раньше 3.9–4.5 fps.
- STATUS ещё пишет «about **4 fps**» prologue GPU-bound — рядом с 5.4 из README; оба на Series S + own upscaler.
- Timeline present-thread ~187 ms: ~55 prepare, ~31 refresh copies, ~76 card wait, ~19 title reads; GPU profiler ~93–111 ms / ~1100 pipelines.
- **0.4.6:** «renderer was rebuilt… lit rooms without ray tracing… On an RTX 3060 this picture currently runs at about **1 fps**… slower than 0.4.5's darker picture (about **5 fps**)».
- RT off by default; с `-RayTracing` на **RX 7900 XTX** bounce/shadows в opening cell (`engine/docs/fork-ray-tracing.md`).
- «**not yet verified playable**»; 30 fps не достигнуты.
- Копии: 286 → **84 MB**/frame; fair texture queue: ~110 waiting vs ≥21 000; world reach ~212 s SSD.
- Шейдеры: 26 084 translate; precompile 25 200 / 25 471 graphics PSO.

Плановое (README table): PC FSR upscaler + framegen — **planned**, не в runtime.

## 3. Уникальные сильные стороны (для Best)

**Тезис Series S / FSR4 → stretch (главный gap Best).** PercyScarlett / CHANGELOG / CREDITS явно: чёрный мир на Series S из‑за console FSR4 (`DeserializeComputePipelineStateX` / FSPX pipelines без PC-аналога); takeover `ffxDispatch` + plain stretch. Кредит: **ScarlettPort** (`over.rs`).

**Критично для этого HEAD:** в `424fc91` **нет** `over.rs`, `stretch.rs`, `ffx.rs`, `victory-loader/src/hooks.rs`. Поиск по `engine/**/*.rs`: нет `OWN_UPSCALER` / `VICTORY_UPSCALER` / `upscale_stretch` / `ffxDispatch` HLE. Документы и лаунчер всё ещё говорят про них (`docs/RUNTIMES.md` → «read by … hooks.rs»; `play-victory.ps1` ставит `SCARLETT_OWN_UPSCALER=1`; launcher `UPSCALERS = title|stretch|fsr`) — **doc/UI drift относительно опустевшего/схлопнутого дерева**. Рабочая GPL-3 реализация stretch сегодня лежит в **PercyScarlett** как порт ScarlettPort:

| Символ / путь (Percy = живой порт) | Роль |
|---|---|
| `victory-hle/src/modules/ffx.rs` (`dispatch`, `LOADER`, `UPSCALE=0x00010001`) | Takeover `amd_fidelityfx_loader_xbox.dll!ffxDispatch` |
| `victory-gpu/src/stretch.rs` (`record_stretch`, CS `stretch`) | Bilinear stretch; header: from ScarlettPort `over.rs` |
| `victory-gpu/src/list.rs::upscale_stretch` | Запись stretch в title command list |
| `apps/victory/src/run.rs` (`TakeDispatch`, `set_real_dispatch`) | Bind import + save real export |

В самом ScarlettPort **остались** смежные куски (не полный fix):

- `victory-hle/.../d3d12x.rs` + `victory-gpu/root.rs::create_deserializer` — «The AMD upscaler's (Series S)» / PC IID.
- `victory-gpu/device.rs` — `CreateCommittedResourceX` comment re AMD upscaler Series S.
- `victory-shader/src/native.rs` — разбор контейнера **FSPX** (FidelityFX ACCC native).
- `LateDlls` в `apps/victory/src/run.rs` — late-load title upscaler DLL (без takeover).

**Не путать** с Best AMD DexNom FSR HLE (`engine-amd/.../fidelityfx.rs`, `-Fsr` / PC FidelityFX) — другой путь, другой продукт.

**Другие полезные дельты vs typical victory-fork / launcher:**

- Картинка: `ambient.rs` (`VICTORY_AMBIENT*`), Look / shader-fix packs (`SCARLETT_LOOK`, `SCARLETT_SHADER_FIXES`), screen workers, fair due (`SCARLETT_FAIR_DUE=2`), `CARD_ROOM_KEPT_MB`, remap lazy / mem subpage / copy noquery.
- Измеренный Stable preset + verified speed set (`READFIX`, `COPY_BACK_ONLY_READBACK`, `NARROW_*`, `PREP_*`, relay=2, precise sync/settle).
- Лаунчер 0.4.6: dump picker, resumable shader build, presets Stable/Look, Series S console toggle, tuning `[upscale]`.
- Dual-runtime packaging (World vs Classic) — архитектурный урок, не копировать xcl.

## 4. Слабости и известные проблемы

- Stretch/FSR4 takeover **отсутствует в опубликованном HEAD** при живых доках/лаунчере — нельзя слепо cherry-pick из этого shallow tree.
- 0.4.6 «полная картинка» ценой ~1 fps на 3060 vs ~5 fps у 0.4.5.
- Shadowed areas тёмные без RT; pipeline freezes на first run; intro cutscene очень медленный.
- Shallow clone: нельзя `git blame` / найти исчезнувший `over.rs` локально.
- XCL: final image black; не playable path для Best.

## 5. Ранжированный список портов в Best

Политика: surgical + tests; dual engines; Series S product path отдельно от DexNom `-Fsr`.

| Rank | Кандидат | Куда | Лицензия | Источник правды | Зачем |
|---:|---|---|---|---|---|
| **1** | FSR4 → stretch takeover: `ffx.rs` + `stretch.rs` + `list::upscale_stretch` + `run.rs` `TakeDispatch` | **оба** `engine` + `engine-amd` (обязателен на Series S / `--console series-s`) | GPL-3 | **PercyScarlett** (порт ScarlettPort `over.rs`); в `ScarlettPort@424fc91` кода нет | Чёрный мир Series S: console FSR4 pipelines без PC equivalent |
| **2** | FSPX native parse (`victory-shader/.../native.rs` `fspx_program` / `native_programs`) | оба (опционально, после #1) | GPL-3 | ScarlettPort `engine/` | Если когда‑нибудь переводить console FSR pipelines вместо stretch; сейчас README планирует PC FSR |
| **3** | Root deserializer + CreateCommittedResourceX wiring for upscaler (`root.rs`, `d3d12x.rs`, `device.rs`) | оба — только если Best отстаёт (сверить diff) | GPL-3 | ScarlettPort `engine/` | Минимальная совместимость title FFX DLL вокруг stretch |
| **4** | Look / ambient / shader-fix packs | оба (picture; off-by-default + A/B) | GPL-3 | ScarlettPort `ambient.rs`, docs RUNTIMES | Тёмные комнаты / faces / ocean texback; не Series S black-world |
| **5** | Fair texture queue + `TEX_SPAN_PCT` + card room cap + screen workers | оба | GPL-3 | ScarlettPort upload/pipeline | Измеренный drain очереди и lighting workers |
| **6** | Verified Stable env bundle (`RELAY=2`, precise sync/settle, READFIX, NARROW_*, PREP_*) | оба — через профили/лаунчер Best, не blind default | GPL-3 ideas | `scripts/play-victory.ps1`, `docs/RUNTIMES.md` | Уже измерено на Series S RTX 3060 |
| **7** | Launcher UX (presets, Series S toggle, Prepare shaders) | scripts/launcher rewrite only | GPL-3 ideas | `launcher/` | Не тащить egui wholesale |

**Игнор / reference-only (xcl policy Best):**

| Что | Почему |
|---|---|
| Весь `runtime/xcl/` | GPL-2.0-only — **не копировать код** |
| `patches/xcl-stack.patch` | Дифф поверх xcl |
| XCL FSR4 probes / `pso::fspx` / HANDOFF «do not emulate console FSR4» / `ffx4_console_upscaler_*` | Идеи OK; реализация — reference |
| XCL HLE kernel/d3d12x/console_list «amd_fidelityfx_*» notes | То же |
| DexNom `-Fsr` / `engine-amd/.../fidelityfx.rs` как замена #1 | Уже в Best; это **PC FSR**, не Series S stretch |
| Blind apply всего `engine/` 0.4.6 renderer base | Другая база/регресс fps; только surgical |

## 6. Главные отличия от типичного victory-fork

1. Продуктовый упор на **Series S** (`--console series-s` default в scripts) vs fork-часто Series X.
2. Заявленный (и у Percy подтверждённый) **upscale dispatch takeover** — в этом snapshot кода нет, только наследие в Percy + docs.
3. `SCARLETT_*` naming, `scarlett.exe`, лаунчер dual World/Classic.
4. Агрессивный merge lineage (VIcky, victory-amd, Belobug ambient, cool_fox LOOK) в одном first-class tree.
5. 0.4.6 «new renderer base for the full picture» — отдельный visual/perf tradeoff.

## 7. Оценки (1–10) — сила доказательств в этом дереве

| Ось | Оценка | Опора |
|---|---:|---|
| Performance claims | **6** | Перцентили + timeline на названном железе; 0.4.6 vs 0.4.5 fps расходятся |
| Series S / stretch fix | **3** в HEAD / **8** через Percy-кредит | Fix доказан у Percy; в ScarlettPort@424fc91 исходника нет |
| AMD support | **5** | RT notes на 7900 XTX; основной FPS — NVIDIA 3060 |
| NVIDIA support | **7** | Основной стенд 3060; полная картинка 0.4.6 |
| DXIL / шейдеры | **7** | 26k translate, precompile, FSPX parse |
| Memory / copies | **6** | 286→84 MB, fair due, lazy remap — заявлены с цифрами |
| Diagnostics | **6** | Timeline, GPU profile, AB tooling |
| UX / лаунчер | **7** | Полноценный egui + presets; upscaler UI без backing в engine |
| Docs vs tree fidelity | **4** | OWN_UPSCALER/hooks/stretch заявлены, файлов нет |
| Stability claims | **4** | Not verified playable; freezes; high RAM |

## 8. Вердикт для merge-policy Best

1. **#1 порт Series S stretch** брать из **PercyScarlett** (уже атрибутирован ScarlettPort GPL-3), внедрять в **оба** движка с тестами layout `ffx.rs` + smoke на `--console series-s`. Не ждать появления `over.rs` в этом shallow ScarlettPort.
2. Текущий ScarlettPort `engine/` — донор **look/queue/speed switches** и FSPX parse; не donor готового stretch.
3. `runtime/xcl/` — только чтение идей (HANDOFF: HLE ffx → simple upscale), **zero code copy**.
4. Не смешивать с AMD DexNom `-Fsr`.

<!-- agent: ff16a1f1-412b-43e2-acf9-61143877b08d -->

# VItoriaBr — отчёт по репозиторию

Источник: только `d:\GTA 6 inD3X\VItoriaBr` (origin `https://github.com/uiliannn/VItoriaBr.git`). Метрики ниже — self-reported из README и docs, не независимый замер.

## 1) Идентичность и линия

| Поле | Факт |
|---|---|
| Что это | Нативный runtime Windows для одного тайтла Xbox Series X\|S: код x86-64 без изменений, платформа GDK/D3D12.X подменяется, GFX10 → DXIL. `README.md`, `docs/architecture.md` |
| База | Форк/продолжение [Marvisak/VIctory](https://github.com/Marvisak/VIctory), GPL-3.0-or-later (`README.md` строки 9, 225; `Cargo.toml` `license`) |
| Версия workspace | `0.1.0`, edition 2024, rust 1.88 (`Cargo.toml`) |
| Коммиты | **382** (`git rev-list --count HEAD`) |
| HEAD | `1361e190b7f46df996f00ea1b540ecf66785127f` — `docs: record the current render and PortWatch evidence fields` (uiliannn, 2026-11-26) |

Интеграции, названные в README и в сообщениях коммитов:

- **fxceless/victory-fork** — рендер мира, освещение, relay/VRAM, DXIL-оптимизатор. В README: sync `4f9a19d`, `b401954`. В истории: `merge: sync fxceless/victory-fork 085ee7c` (сообщение коммита `4e038bf`: 10.3 fps, `VICTORY_INDIRECT_GATHER`, fpsbox, `VICTORY_SHOT`, `VICTORY_WINDOW_UPLOAD`). `docs/comparative-performance-hypotheses.md` фиксирует ancestry `victory-fork` `0b0074e`.
- **myokex/victory-amd** — XOR swizzle / `VICTORY_TEXTURE_BACK` (`1544bd5`), `VICTORY_TABLE_BUFFERS`, `VICTORY_SYNC_NULL_SKIP`, `VICTORY_TEXTURE_HEAPS`, `VICTORY_STAGING_BLOCKS` (`c3723f3`). README и коммиты `8c0758d`, `5668b8b`, `ef7dad2`.
- **Belobug/VIctory-Belobug-AMD** — ambient pass `VICTORY_AMBIENT` (README); thin LTO (`a23d1b4` в сообщении `4e038bf`).
- **trustno1-coder/VIctory-NVIDIA** — `VICTORY_DYNAMIC_SLOTS` (`a9632bc`), второй present plane (`7997a20`; также fxceless PR 1189). Коммиты `e40fba4`, `85615ad`.

PR сообщества, перечисленные в README (строки 60–64): `#6` (`victory warm`), `#3` (Linux portable CI + `docs/visao-geral.md`), `#7` (stride 16 байт в `SLOT_VIEWS`), `#10` (RDNA2 LDS bounds), `#11` (форматы текстур 189–191), `#12` (`dot4AddPacked`).

Игровых файлов в репо нет: `docs/asset-policy.md`.

## 2) Заявленный статус, FPS, железо, PortWatch

Дата секции: **2026-11-26** (`README.md` «Status e Progresso»).

**Железо (единственная измеренная конфигурация в README):** Windows 11 Pro (build 26300) · Ryzen 7 5700X · 40 GB RAM · NVIDIA RTX 5060 Ti 16 GB (SM 6.6 + Mesh Shaders, драйвер `621.24`) · дамп Xbox Series `1.0.2.1`.

**FPS и кадр:**

- Меню и видео: **30 fps**.
- Мир 3D на пресете `main`: **до 6 fps**, в таблице PortWatch **4–6 fps**; draws **1 700–4 400** / frame (в шапке также **3 500–4 400**).
- Тюнинг: `VICTORY_TABLE_BUFFERS=1` + `VICTORY_SYNC_NULL_SKIP` + `VICTORY_INDIRECT_GATHER=1` «удвоили» FPS: **2,7 → 5,8 fps** при `3840x2160`; `preparing` ~230 ms → ~105–113 ms.
- **22 fps** — «лучшая» замерка открытого мира **экспериментального GPT-билда** (RTX 5060 Ti, 1080p), **не влита в пресет `main`**. README прямо говорит, что PortWatch может оставить старые числа до ручной ревизии.
- Коммит `4e038bf` в сообщении упоминает **10.3 fps** у sync `085ee7c` — это цифра донора, не текущий пресет README.
- Пример сессии v19, 25/11: процесс **2 ч 12 мин**, **14,9 GB** RAM, **~10 ч** CPU.

**PortWatch** (`README.md`, таблица «Evidências para o PortWatch»; автор пишет, что это не самооценка, но поля предлагаются к ревизии):

| Поле | Текст README |
|---|---|
| Playable | Мир, управляемый персонаж, HUD/субтитры |
| Story | Пролог пройден, первая сюжетная миссия достигнута; дальше стоп. Не весь акт |
| Rendering | Оценка автора **~95%** консоли; остаются мелкие глитчи и часть зон/эффектов |
| Performance | 30 / 4–6 / 22 fps как выше |
| Stability | Долгие сессии без TDR; редкие краши на входе в мир и в отдельных сценах. **«Não é stable»** |
| Код | 26 599 контейнеров, 25 344 PSO на RTX 5060 Ti |

Предлагаемые авторами поля: `playable=1`, `story=0.25`, `render=0.95`, `fps=22` (эксперимент), `stability=0.55`. Сами помечают: self-reported, PortWatch должен сверить с видео/логами.

**Стадии (таблица Blackwell):** boot/язык/legal — 30 fps; интро с аудио; аккаунт/профиль/сейвы; загрузка ~50 с; 3D (катсцена, первая комната, открытый мир) — live, «zero TDR» на этом пресете. Ниже в том же README предупреждение: вход в 3D на реальной GPU **всё ещё может дать TDR**; для безопасного просмотра — профиль `diag` и `VICTORY_D3D12_WARP=1`.

## 3) Сильные стороны, которые README и код фиксируют

**Покрытие шейдеров / PSO** (`victory translate --validate --pipelines`, `dxil.dll` SDK `10.0.26100.0` + драйвер `621.24`):

- 26 599 контейнеров; 26 148 программ в IR, «100% структурированы», 40,6 млн инструкций IR.
- DXIL: **25 741 / 25 758 (99,9%)**; валидатор **25 670**; PSO **25 344 (98,5%)**.
- VS+PS: 14 248/14 259 emit, PSO **100%**. Mesh: 8 765/8 765 emit, PSO **100%** (валидатор 8 694). Compute: 2 728/2 734 emit, PSO **2 331 (85,4%)**.
- 397 отказных compute PSO — шейдеры, которым нужен **wave64**; NVIDIA — wave32.

**NVIDIA Blackwell / wave32** (коммиты в README: `bd33acc`, `a13a719`, `1ece3a6`, `911267c`, `808a209`, `crates/victory-shader/src/emit/lower.rs`): лимиты mesh output, LDS OOB как на RDNA2, `s_barrier` вне post-dominator → memory fence вместо `BAR.SYNC`. Анти-TDR: один command list на fence (`host.rs`), обнуление битых `DispatchMesh`, `BUDGET = 2^22`, `VICTORY_SHADER_LOOP_LIMIT` и в release (default 4096).

**Документ по path tracing / RT:** `docs/fork-ray-tracing.md` (статус **2026-11-25: ничего ещё не освещено лучами**). Описаны 49/52 builder-программ, 59/64 trace, эмуляция `image_bvh*_intersect_ray`, эталон `crates/victory-shader/src/bvh.rs` (311 случаев GPU vs Rust). Включено только opt-in: `VICTORY_BVH_BUILDER=1`. README: три шейдера `v_readfirstlane_b32` переводятся на wave32; **2 PSO builder всё ещё отказаны**.

**Слияния сообщества** — список PR в п. 1, плюс локальные фиксы подписей и `SLOT_VIEWS` (п. 5).

## 4) Слабости и известные проблемы (только из README/docs)

- Открытый мир на `main`: **4–6 fps**; 22 fps не в пресете по умолчанию.
- Стабильность: краши на переходе в мир и в отдельных сценах; формулировка **«не stable»**. Предупреждение о TDR остаётся, несмотря на «zero TDR» на одном пресете RTX 5060 Ti.
- Сюжет: стоп на **первой миссии**.
- Рендер: оценка автора ~95%; «glitches menores e algumas áreas/efeitos».
- 397 compute PSO не создаются на NVIDIA (wave64).
- RT не работает end-to-end: builder в реальном прогоне остаётся выключенным; 5 shadow-mask trace не переводятся; доступ к странице без host-копии теряется; стоимость на GPU не измерена (`docs/fork-ray-tracing.md`, «Known gaps»).
- Память: ошибка Windows **1455** при нехватке commit; совет pagefile 16–24 GB. Узкое место — копии unified→discrete (`docs/visao-geral.md` §5).
- `VICTORY_CARD_FETCH_INFLIGHT=1` режет `copying back` (~162 → ~45 ms), но GPU-время растёт (~50–65 → ~200–330 ms) и FPS падает (**1.9–2.6** против **3.5–6.0**).
- Пресет 8 GB (RX 6500 XT, PCIe 3.0 x4, HDD): риск paging, чёрной кожи, `0x887A0006`. **Замеров FPS на AMD в README нет** — только NVIDIA Blackwell.
- `docs/comparative-performance-hypotheses.md`: на AMD-форках фиксировались device removal (Belobug #26, RX 7700 XT), VItoriaBr #5 / ZTRX #109 — похожая сигнатура драйвера. Это наблюдения связанных репозиториев, не бенчмарк этого дерева.
- В `Cargo.toml` явно ослаблены clippy-линты: 11 `unsafe` без SAFETY в новом GPU-коде (`undocumented_unsafe_blocks = "allow"`).

## 5) Ассеты, которые имеет смысл переносить

| Путь | Зачем |
|---|---|
| `docs/visao-geral.md` | Единственный дидактический разбор барьеров (GDK, D3D12.X, GFX10, unified memory, wave, RT) с mermaid и картой crates. Пришёл с PR `#3`. |
| `docs/fork-ray-tracing.md` | Контракт RT этого тайтла: не DXR, а compute + `image_bvh*_intersect_ray`, гейты `VICTORY_BVH_BUILDER` / `VICTORY_BVH_QUARANTINE`, список дыр. |
| `docs/precompilacao-shaders.md` | Что покрывает `victory warm` и как читать лог. |
| `docs/performance-architecture.md`, `docs/comparative-performance-hypotheses.md` | Разбор стоимости кадра и отличий от Belobug / victory-fork / ZTRX, с оговоркой, какие цифры отозваны. |
| `crates/victory-shader/src/emit/shader.rs` | `reconcile_row_interp` (строки 1006–1038): одна интерполяция на row подписи. README: восстановление после большого merge, **~250** шейдеров перестали падать в `dxil.dll`; порядок `ISG1`/`OSG1` как на консоли закрыл **33** input + **39** output signature. Коммиты README: `c0b60a0`, `5943771`. v7: 25 588 validated (было 25 413). |
| Там же `SLOT_VIEWS = 252`, `SLOT_VIEW_BYTES` (address/len/stride), плюс `SLOT_STRIDES=255`, `SLOT_MEMORY=254`, `SLOT_FAULTS=253` | Root SRV, когда индекс дескриптора считается в рантайме. Хост: `crates/victory-gpu/src/descriptor/host.rs`, `draw.rs`, `pipeline/host.rs`. README: `b62bbc0`, `18df163`, `77ad907`, `lower.rs`. Категории «descriptor read only as data» (40), «out of bound coord» (3), «descriptor chosen by control flow» (40) обнулены. PR `#7` — stride 16 байт. |
| `crates/victory-shader/src/emit/lower.rs` | MIMG `a16`, LDS byte/half, cubemap `image_sample_d_cl` (`grads=2`, +27 шейдеров), два immediate sampler через phi → static sampler range (`67bb579`, `c248547`: 37 `PS_TexturedLit` + 3 `MST_DS`). |
| `crates/victory-shader/src/bvh.rs` | Эталон пересечения узла BVH для сверки с DXIL. |
| `crates/victory-gpu/src/memory.rs` + `shadow.rs` / `watch.rs` | Каталог страниц 64 KiB и shadow/watch — слой, который `visao-geral.md` называет причиной низкого FPS. |
| `crates/victory-gpu/src/{shadow,host,indirect,draw}.rs` | Трекинг состояния `Shadow` (`GENERIC_READ` / `UNORDERED_ACCESS`); README: обнулены ошибки барьеров D3D12 Debug Layer (`id=527`, `IASetVertexBuffers`). |
| `victory.example.toml` + блок env в README | Два пресета (16 GB NVIDIA relay=2 и 8 GB AMD relay=0) и HUD `VICTORY_FPS_COUNTER` (`VITORIABR \| FPS \| MS \| DRAWS`). |

## 6) Пять отличий этого дерева

1. **Публичная таблица PortWatch** с разведением 4–6 fps (`main`) и 22 fps (GPT-билд не в `main`) и явным `stability=0.55`.
2. **Замер PSO на Blackwell:** 98,5% принятых PSO и разбивка VS/PS/Mesh/Compute, плюс волновые фиксы под wave32.
3. **`SLOT_VIEWS` + примирение подписей DXIL** — конкретные коммиты и счётчики закрытых категорий валидатора.
4. **Документ RT** (`fork-ray-tracing.md`) с честным статусом «ничего не освещено» и opt-in builder, а не заявкой, что GI уже работает. Свет сцены сейчас — `VICTORY_AMBIENT=0.6` (depth-bounds, порт Belobug).
5. **Слой тюнинга памяти/копий**, собранный из нескольких форков: relay 2, copy queue, table buffers, texture readback/XOR, page writes `slots`, отдельный пресет 8 GB — и двустрочный HUD.

## 7) Оценки 1–10

Шкала: насколько этот репозиторий **подтверждённо силён** по оси, а не насколько подробен текст. Всё self-reported, одна машина NVIDIA.

| Ось | Балл | Опора |
|---|---|---|
| Заявления о производительности | **5** | Цифры конкретные и с оговорками, но мир на `main` — 4–6 fps; 22 fps не в дереве по умолчанию; 10.3 fps — сообщение чужого sync |
| Поддержка AMD | **4** | Есть пресет RX 6500 XT и порты myokex/Belobug (LDS, текстуры, ambient). Своих FPS/PSO на AMD в README нет; связанные issues про device removal |
| Поддержка NVIDIA | **8** | Единственный полный прогон: Blackwell, драйвер, draws, TDR-чанкинг, wave32, 25 344 PSO. Дыра — 397 wave64 compute |
| DXIL / шейдеры | **8** | 99,9% emit, 98,5% PSO, закрытые классы валидатора, тесты wave64→wave32 (`#93` в истории). Не 10: compute 85,4%, RT-программы не все |
| Слой памяти | **6** | shadow/watch/relay/page faults описаны и тюнятся; README сам показывает, что это главный потолок FPS и источник 1455 / чёрных текстур |
| Диагностика | **8** | Профиль `diag`, WARP, DRED, GBV, PNG capture, `VICTORY_SKIP_PIPELINES`, HUD, `victory census` / `translate --validate` (`README`, `visao-geral.md`) |
| UX / лаунчер | **4** | CLI `victory.exe` + десятки env + `victory.toml`. Отдельного GUI-лаунчера в дереве нет; управление с клавиатуры таблицей есть |
| Документация | **8** | Двуязычный README, `visao-geral`, architecture, RT, perf, asset policy, shader warm. Минус: часть цифр fps в истории коммитов расходится с текущим пресетом, пока не прочитаешь оговорку |
| Заявления о стабильности | **4** | Авторы сами: не stable, редкие краши, TDR всё ещё возможен. «Zero TDR» — про один пресет на 5060 Ti, не про продукт в целом |

Итог по фактам репо: это активный бразильский форк VIctory с самым подробным в этом дереве отчётом по NVIDIA Blackwell и шейдерному покрытию; играбельность заявлена до первой миссии при единицах–низких десятках fps, луч трассировки не включён, стабильность авторами не заявлена.

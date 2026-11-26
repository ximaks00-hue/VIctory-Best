<!-- agent: klbf-lab donor study -->

# klbf-lab — отчёт по репозиторию

Источник: только `d:\GTA 6 inD3X\klbf-lab` (origin `https://github.com/PastiiJay/klbf-lab`). HEAD = `0c529ca05c68e3d8a77f2a66143cb43b6b90e225` (**shallow**, `rev-list --count` = **1**). Лицензия workspace: **GPL-3.0-or-later**. Хирургические порты в Best — OK с кредитом PastiiJay / исходных авторов фиксов.

> **Важно про ветки.** Рабочий клон — `main` (стабильный код **Lab 35**). Цифры **~14 fps / 37 мин**, `play.ps1`, Lab 61/63 и бенч BM-v1 как «сертифицированная игра» относятся к **`beta-2`** (и water Lab 39 — к **`beta`**). В этом shallow-снимке веток `beta` / `beta-2` **нет**; код FG и water physics в дереве **не найден** (см. §5–6).

## 1. Идентичность и происхождение

| | |
|---|---|
| Remote | `PastiiJay/klbf-lab` |
| HEAD | `0c529ca` — «Bench BM-v1: first community result (RTX 4070, issue #90)…» |
| Автор / дата HEAD | PastiiJay, 2026-11-26 |
| Коммитов в клоне | **1** (shallow) |
| Лицензия | GPL-3.0-or-later (`Cargo.toml`, `LICENSE` GPLv3) |
| База | Marvisak/VIctory + fxceless/victory-fork; кредиты myokex/victory-amd, vx-layer, XTP, BrokeAsh (RDNA4), upstream PR #334 / #1271 / #1599 / #1696 |

Слой: Xbox Series X\|S → Windows x64, Rust, D3D12. Архитектура стандартная VIctory (`docs/architecture.md`): loader → HLE → gpu → shader. `victory.example.toml` — только пути `game_dir` / cache / data; игровые флаги живут в env.

## 2. Заявленный статус, FPS, железо (цитаты README / docs)

**Стенд автора (везде один):** RX **9070 XT** 16 GB (RDNA4, Adrenalin 32.0.32029.2010), Ryzen 7 **9800X3D**, 32 GB, Windows 11.

### Lab 35 (`main`, стабильный код этого клона)

| Стадия | Статус | Notes |
|---|---|---|
| Меню / intro | ✅ 30 fps | |
| Пролог, камера в камере | ✅ ~**7.3** fps avg (1% low 7.0, peak 7.7, 72 min) | Series S 720p→1080p FSR |
| Пролог в игре | 🟡 ~**5.7** fps | |
| Лодка (миссия 2-го персонажа) | 🟡 ~**6.3** | на Lab 35 лодка на дне; water fix — Lab 39 `beta` |
| Open world | ✅ на test Lab 39/42 | ~5–8 fps walking/driving |
| Рекорд без краша | ✅ **77 min** (Lab 39, stopped by choice) | политика: не публикуют билд, который у них крашился |

Натив без FSR: ~**5** fps (~200 ms/frame).

### Lab 61 / бейдж «14.0 fps» (`beta-2` — **не этот клон**)

README: реальная сессия **37 min**, avg **14.0**, median 14.5, 5% low 1.8, 1% low 0.4; Series S + **FSR 4**; пики по ситуациям до 27 (небо) / 12 (быстрая езда со стримингом). Пролог→open world с новым сейвом — заявлено; цифры привязаны к beta-2, не к Lab 35.

### BM-v1 (документы есть в клоне)

| Run | GPU | avg fps | Notes |
|---|---|---:|---|
| PastiiJay reference | RX 9070 XT | **14.3** | profile S · FSR · textures ≤1024 |
| Community (issue #90) | RTX 4070 | **8.3** | profile X, none; JSON в `docs/klbf/bench/bm-v1/` |

Метод сравнения между проектами: `docs/klbf/MEASUREMENT.md` + `tools/fps-session.py`. Hands-off bench: `docs/klbf/BENCH-BM-V1.md`.

## 3. Уникальные сильные стороны (код **в этом дереве**)

**AMD purple / wave32-on-wave64.** `VICTORY_PS_HALVES` (on unless `0`) — PS/VS console wave32 как две половины host wave64 с per-half ballot/reductions (`victory-shader/.../lower.rs`). `VICTORY_NAN_GUARD` (on unless `0`) — NaN→0, Inf→±65504 на colour export / typed store. Это то, что README называет «Console wave32 programs on 64-lane AMD» + NaN guard (ещё PR-предложение fxceless#837). В Best **`engine-amd` символов `PS_HALVES` / `NAN_GUARD` нет**.

**Resumable pipeline pre-build под краши `amdxc64.dll`.** `apps/victory/src/prebuild.rs`: сейв каждые **200** пайплайнов и каждую минуту; `prebuild-inflight.txt` → после краша одиночный прогон виновника → `prebuild-crashed.txt`; рантайм `pipeline/library.rs::crashed()` скипает их как `VICTORY_SKIP_PIPELINES`. В Best нет `prebuild.rs`; есть Belobug **`VICTORY_COMPILER_GUARD`** (VEH) — другой слой, не взаимоисключающий.

**FidelityFX HLE-путь klbf.** `crates/victory-gpu/src/ffx.rs` + `ffx/{simple,rgb9e5}.rs`, HLE `victory-hle/.../ffx.rs`. Env: **`VICTORY_FFX_DIR`** (SDK 2.4 `signedbin`), **`VICTORY_FFX_SIMPLE=1`** (bilinear без SDK). rgb9e5 fallback для FSR output. Best уже имеет DexNom **`fidelityfx.rs`** / **`VICTORY_FIDELITYFX_DIR`** / **`VICTORY_FSR_4K`** (`-Fsr`) и **явно отказывает frame generation** («other effects (frame generation) are refused»).

**Загрузка мира / DirectStorage.** `VICTORY_PIPELINE_GATE_S` (дефолт 120 s суммарного wait на пайплайны при load) — в Best нет. `VICTORY_PAGE_LIST=enqueue|submit|late` — режим чтения page lists (анализ JappertjeV); Best имеет page-list логику, **без** этого env-переключателя в grep.

**Прочее, уже частично перекрытое Best.** `VICTORY_WIDE_BACK`, `LATE_WAIT`, `TEXTURE_SWEEP`, `TEXTURE_QUEUE_MB/MS` (алиасы STAGE_*), `READ_BACK`, `SHADER_OPT=0` для AMD, `PRESENT_PLANE`, `RELAY_COPY_QUEUE`, skip `39f0e9aeb156a61c` (`docs/klbf/skip-amd.txt`).

**Методика и UX-доки.** `docs/GUIDE.md`, MEASUREMENT, BM-v1 JSON/board tools — сильный donor для скриптов/сравнения, не для слепого merge движка.

## 4. Слабости и известные проблемы

Из README (Lab 61 / известные; часть — beta):

- Фризы при заполнении VRAM/RAM (`-LowMemory` на beta launcher).
- Мерцание теней у деревьев; дальние деревья иногда чёрные вспышки.
- **Поверхности воды не рисуются** (прозрачные); физика плавания работает; на Lab 35 лодка на дне.
- Зеркала чёрные (**нужен RT**).
- Стёкла машин не рисуются.
- Series S + upscale; натив медленнее.
- Меню чёрные при recommended settings — жать A на паде.
- Одна машина автора для главных цифр; community BM-v1 на 4070 заметно ниже.

**Долг Best (RTV race, ASYNC pin, visual shadows / RT GI):** в klbf **нет** целевых фиксов RTV ring / ASYNC pin. Тени мерцают (известный баг), зеркала = «need ray tracing»; `docs/fork-ray-tracing.md` — общий fork-док, не закрытие Best RT GI debt.

## 5. Активы, которые стоит переносить

| Путь | Зачем | Куда |
|---|---|---|
| `crates/victory-shader/src/emit/lower.rs` (`half_waves` / `VICTORY_PS_HALVES`, `nan_guard` / `VICTORY_NAN_GUARD`) + ключи в `shader_cache.rs` | Purple/magenta на RDNA wave64 | **engine-amd** first |
| `apps/victory/src/prebuild.rs` + `pipeline/library.rs::crashed` + `prebuild-crashed.txt` protocol | Offline resume после `amdxc64` death; дополняет COMPILER_GUARD | **engine-amd** |
| `crates/victory-gpu/src/pipeline/make.rs` (`VICTORY_PIPELINE_GATE_S`, loading budgets) | Стены/лица не теряются при load | **engine-amd** (потом both) |
| `crates/victory-hle/src/modules/dstorage.rs` (`VICTORY_PAGE_LIST`) | A/B тайминга page lists | both (низкий риск knob) |
| `crates/victory-gpu/src/ffx/simple.rs`, `ffx/rgb9e5.rs` | Fallback без SDK / rgb9e5 FSR output | сравнить с DexNom `fidelityfx.rs`; **не** слепо дублировать |
| `docs/klbf/MEASUREMENT.md`, `tools/fps-session.py`, BM-v1 | Общий протокол FPS для Best | scripts / analysis only |
| `docs/klbf/skip-amd.txt` | Один skip `39f0e9aeb156a61c` | engine-amd play profiles |

**Не портировать с этого shallow HEAD (нет кода / только README):**

| Claim | Факт в дереве |
|---|---|
| `VICTORY_FRAMEGEN=1` | **0** вхождений в `*.rs`; только README «Built by KLBF Lab» |
| Water physics (GPU height readback + XOR swizzle) | На **main** нет; на **`origin/beta` `6cce57e`** — в CHANGELOG/README + интеграция vx-layer/XTP (follow-up fetch 2026-11-26) |
| `VICTORY_FRAMEGEN` | На **main** 0 hits; на **`origin/beta`** — полный путь в `crates/victory-gpu/src/ffx.rs` (`FRAMEGEN_DLL`, `framegen_on`) |
| `play.ps1` | README Lab 61 `beta-2` `3a2c4dd`; проверить после checkout beta-2 |
| BrokeAsh «RDNA 4 shader compiler workaround» | В коде клона явной метки BrokeAsh нет; ближе всего prebuild-crash + skip list |

## 6. Diff-mindset vs Best `engine-amd`

| Тема | klbf-lab (этот HEAD) | Best already |
|---|---|---|
| FSR upscale HLE | `ffx.rs`, `VICTORY_FFX_DIR`, Series S 720→1080 | DexNom `fidelityfx.rs`, `VICTORY_FIDELITYFX_DIR`, `-Fsr` 4K presets |
| Frame gen | README only | DexNom **отказывает** FG |
| Wave32 halves / NaN | `PS_HALVES`, `NAN_GUARD` | **нет** (есть Belobug ambient magenta filter — другой scope) |
| Driver compiler crash | `prebuild-crashed.txt` + resume | `COMPILER_GUARD` VEH |
| Pipeline wait on load | `PIPELINE_GATE_S` | `PIPELINE_WAIT_MS` / `PIPELINE_WAIT_SHARED` |
| Texture / shadow sync | `WIDE_BACK`, `TEXTURE_SWEEP`, queues | уже есть (cool_fox / upstream) |
| GPU→CPU readback | `VICTORY_READ_BACK` (default on) | то же имя / путь в `list.rs` |
| Water | не в main | открытый долг; брать с `beta` или vx-layer/XTP напрямую |
| RTV / ASYNC pin | не трогает | открытый долг Best |
| Play launcher | GUIDE + env block; `play.ps1` на beta-2 | Best/Belobug `play.ps1` уже |

## 7. Оценки (1–10)

Оценки — сила **доказательств в этом репо/клоне**, не маркетинговый бейдж.

| Ось | Оценка | Опора |
|---|---:|---|
| Performance claims | **6** | Lab 35 таблицы + results.md честные; 14 fps — beta-2, не верифицируется кодом клона. BM-v1 JSON есть. |
| AMD support | **8** | Основной стенд 9070 XT; purple fix + prebuild crash + skip; RDNA2 community reports. |
| NVIDIA support | **4** | «welcome»; один BM-v1 на 4070 (8.3); не primary. |
| DXIL / шейдеры | **7** | PS_HALVES + NAN_GUARD измеримо убрали purple; SHADER_OPT=0 обязателен на их AMD. |
| FSR / FG | **5** | Upscale path реален (`ffx.rs`); FG — claim без кода; Best FSR 4K уже сильнее по 4K. |
| Water / physics GPU | **2** | На этом HEAD нет; только README + credit на beta. |
| Diagnostics / method | **8** | MEASUREMENT, fps-session, BM-v1, results.md, GUIDE. |
| Docs | **8** | README, GUIDE, architecture, klbf/* — ясно разделяют Lab 35 vs beta. |
| Stability claims | **7** | 74–77 min without crash на их тестах; политика «не публикуем крашнувший билд»; оговорка one machine. |
| Merge readiness for Best | **6** | Хирургия AMD-half + prebuild + gate — да; FG/water/14fps — сначала `beta`/`beta-2` fetch. |

## 8. Ранжированные кандидаты на порт

| Rank | Candidate | Engine | Risk | Tests |
|---:|---|---|---|---|
| **1** | `PS_HALVES` + `NAN_GUARD` (lower.rs + shader_cache keys) | **engine-amd** first | Medium: меняет shading; нужен A/B на 7900XTX/9070 | Пролог cell colour (нет magenta blocks); unit на nan_guard; 10+ min no device loss |
| **2** | Resumable prebuild + `prebuild-crashed.txt` skip | **engine-amd** | Low–med: ортогонален COMPILER_GUARD | `translate --cache --pipelines` crash→resume→clean finish; game skips listed keys |
| **3** | `VICTORY_PIPELINE_GATE_S` loading waits | **engine-amd** → both | Medium: влияет на load hitch vs watchdog | Load into cell: walls/faces present 5/5 runs; compare gate 0 vs 120 |
| 4 | `VICTORY_PAGE_LIST` knob | both | Low | A/B enqueue/submit/late на стриминге текстур |
| 5 | `FFX_SIMPLE` / rgb9e5 pieces only | engine-amd (opt-in) | Med: конфликт с DexNom FSR | Без SDK: simple upscale; с SDK: не ломать `-Fsr` |
| 6 | MEASUREMENT / fps-session / BM-v1 harness | scripts | Low | Прогон на Best log → те же три таблицы |
| — | **FRAMEGEN** | — | **Block** | Нет кода в HEAD; не портировать из README |
| — | **Water physics** | engine-amd later | High until `beta` fetched | Сначала diff vs vx-layer/XTP / klbf `beta`; лодка float A/B |
| — | RTV race / ASYNC pin / RT GI | — | n/a | klbf не закрывает |

**Политика:** surgical + tests; RDNA-specific → `engine-amd` first; не blind-apply beta README claims на main tree.

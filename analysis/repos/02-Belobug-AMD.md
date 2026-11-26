<!-- agent: 3273d7ee-14b9-465e-b6a1-9354e8f25ce0 -->

В одном git-репозитории лежат **две разошедшиеся линии**. Рабочая копия и `origin/HEAD` — ветка `rx9070xt`. Собственный статус Belobug под RX 9070 XT записан в `origin/main`, и этого текста в рабочей копии нет.

## 1. Identity и lineage

| | |
|---|---|
| Remote | `https://github.com/Belobug/VIctory-Belobug-AMD.git` |
| Ветка на диске | `rx9070xt` (то же, что `origin/HEAD`) |
| Коммиты | **622** (`git rev-list --count HEAD`) |
| HEAD | `81ebb7bdc9b7ca6ec2f3169973f50be77c7c803c` |
| Сообщение | `RX 9070 XT fixes: magenta filter, VRAM eviction, keep_shown guard, lock-free compiler VEH` |
| Автор HEAD | beloooo, 2026-11-25 |

Общий предок с `origin/main`: `8e79c80` (upstream VIctory на 2026-11-24, так пишет README `main`). От него: **421** коммит только на `rx9070xt`, **550** только на `main`. На `main` **751** коммит, кончик `4f62c2a` — `The ambient light follows the sky by default` (beloooo).

Что говорит README **рабочей копии** (`README.md`):

- Форк [Marvisak/VIctory](https://github.com/Marvisak/VIctory).
- Старт от [fxceless/victory-fork](https://github.com/fxceless/victory-fork).
- Команда клонирования указывает на `https://github.com/avatarmanz/VIctory-7900XTX` (коммит `0a43566`).
- `Belobug/VIctory-Belobug-AMD` в том же README назван **донором** (ambient, pipeline workers, romainhedouin), а не этим деревом. То же в `docs/findings.md` (раздел «The other repositories»).
- Авторство истории: 276 коммитов `local`, 104 `Marvis`. Коммит beloooo на этой ветке один — HEAD.

`docs/README-fxceless.md` — сохранённый README fxceless, со статусом **другой** машины (RTX 4070, 2–4 fps). Upstream-таблица в том же файле: RX 6700 XT, мир 1–2 с на кадр.

## 2. Заявленные статус, FPS, железо

**Рабочая копия, `README.md` (2026-11-25), одна машина:** Windows 11, i9-12900K, 64 ГБ, **RX 7900 XTX**, 1440p, профиль Series X. Цель «мир на 30 fps» сформулирована как ещё не достигнутая. Два дня раньше те же сцены были **280 ms** на кадр.

| Сцена | Заявлено |
|---|---|
| Меню, видео, загрузки | 30 fps |
| Пролог, интерьеры | 50–75 ms (13–20 fps) |
| Первая миссия с лодкой | 46–53 ms (19–22 fps) |
| Уличная погоня | 100–165 ms (6–10 fps) |
| Пешком, лагерь | 60–90 ms |
| Полёт | 42–57 ms |
| Самая длинная сессия | 41 минута без краша |
| Память | 40–46 ГБ private; **рекомендуют 64 ГБ** |

`docs/findings.md`: медиана пролога 280 → 124 → 103 → 75 → **46–65 ms**; на воде 46–53 ms. Сборка — diagnostics, скриншот раз в секунду. Разницу меньше ~5 % просят не читать.

**`origin/main`, README (в индекс рабочей копии не входит):** «Not playable yet: **5 to 7 frames per second**». Машина: Windows 11, **RX 9070 XT 16 ГБ**, Ryzen 7 9800X3D, 64 ГБ, Series X. «Nothing here has been run on an NVIDIA or Intel card.» Мир 5–8 fps (7.2–7.7 стоя на месте при 8800 draw). Память ~22 ГБ RAM и видео больше, чем есть у карты; после четверти часа езды процесс ~33 ГБ. Телефон в игре ломает свет. Один driver timeout в той сессии.

## 3. Сильные стороны относительно типичного VIctory-форка

По файлам **рабочей копии** (часть взята у fxceless, DexNom, ZJOU, Belobug — источники названы в коммитах и `docs/findings.md`):

- Лаунчер `scripts/play.ps1`: набор `VICTORY_*`, `-Safe`, `-RayTracing`, сброс чужих `VICTORY_*` кроме путей.
- Замеры, а не только флаги: `docs/findings.md` (разбивка кадра ~55 ms: поток подготовки 48 ms, карта ~41 ms занята, 36 000 list calls / 230 ms на 8 потоках).
- Реплей кадра без тайтла: `docs/replay.md`, код `crates/victory-gpu/src/replay`.
- Ambient-оценка по кадру, не константа: `crates/victory-gpu/src/ambient.rs` (`CS_CacheScreenSpaceRadiance`, ячейки 64×36). Константа beloooo оставлена как `VICTORY_AMBIENT=constant:<level>`.
- Трассировка лучей тайтла как compute + эмуляция DXIL: `docs/fork-ray-tracing.md` (52 builder, 59/64 trace, тест 311 случаев против `crates/victory-shader/src/bvh.rs`). В `play.ps1` включается `-RayTracing` → `VICTORY_BVH_BUILDER=1`. Заявлено +~40 ms карты; в дорме 75 из 90 ms против 34 из 64.
- RDNA float как хостовые опкоды: `VICTORY_RDNA_FLOAT` в `crates/victory-shader/src/emit/mod.rs` — на 7900 XTX 18.4 → 17.6 ms.
- HEAD под 9070 XT: VEH на краш `amdxc64.dll` (`VICTORY_COMPILER_GUARD`, по умолчанию включён) в `crates/victory-gpu/src/pipeline/make.rs`; пороги вытеснения VRAM 82/90 % в `vram_keep` (`crates/victory-gpu/src/host.rs`); отсев мадженты в шейдере ambient; `keep_shown` только при `room_lately()`.

**Только `origin/main`** (в рабочей копии строк нет): `VICTORY_HOIST_CLAMPS` (225 → ~80 ms GPU на ~9000 draw), `VICTORY_STRETCH` (copy-back 36 → 12 ms), `VICTORY_AMBIENT_SKY`, `VICTORY_AMBIENT_REFLECT`, FPS в углу, хеш DXIL под Radeon GPU Detective, `docs/view-heap-limit.md`, `docs/wave64-on-wave32.md`. README `main` прямо пишет, что кода fxceless и victory-amd в том форке нет.

## 4. Слабости и известные проблемы

Из `README.md` рабочей копии:

- Деревья, растения и дальние здания мерцают.
- Слабо освещённые комнаты слишком тёмные без `-RayTracing`.
- Текстуры только что попавшего в кадр появляются с опозданием.
- Первый запуск на новом драйвере или сборке заикается, пока драйвер собирает пайплайны (`victory warm`).
- Запись кадра в мире обрывает собственный watchdog тайтла.
- `docs/findings.md`: device loss ~раз в 16 минут «likely fixed, not proven» (`VICTORY_SHOW_AFTER=1`); дыры в тенях из-за helper lanes на AMD; `VICTORY_SHADER_OPT=127` на этой карте без выигрыша; `VICTORY_RDNA_FLOAT` дал 0.8 ms; 270–660 с сессии — кадры >200 ms из-за новых пайплайнов; 40–46 ГБ (аллокаторы списков 9 ГБ, окна 7, загрузки 4).
- `docs/fork-ray-tracing.md`: динамические BVH наезжают друг на друга; реплей захватов 2026-11-25 вешает карту; 5 shadow-mask программ не переводятся.

Из README `origin/main` (если брать линию Belobug): телефон гасит мир; слоты дескрипторов кончаются и дропают draw; текстуры режутся до 1024 px (`VICTORY_TEXTURE_MAX=2048` уводит 16 ГБ карту на 1–2 ГБ за бюджет); `VICTORY_RAYS=1` снимает устройство примерно через 1.5 минуты; 266 программ не переводятся; падают `lists_are_cut_at_waits_that_follow_work` и пять тестов `xmem`; Windows 10 не проверялась.

Комментарий над `vram_keep` всё ещё говорит «under 88 %», код HEAD уже сравнивает с 82 и 90.

## 5. Что имеет смысл переносить

Из **рабочей копии** (пути есть на диске):

| Путь | Зачем |
|---|---|
| `scripts/play.ps1` | Готовый набор быстрых свитчей и безопасный откат `-Safe` |
| `docs/findings.md` | Привязка каждого выигрыша к миллисекундам на 7900 XTX |
| `docs/replay.md`, `crates/victory-gpu/src/replay` | Запись и повтор кадра, сравнение шейдеров, `--pixel` |
| `crates/victory-gpu/src/list/thin.rs` | `VICTORY_THIN`: запись list calls и перевод 8 потоками (75 → 68 ms в findings) |
| `crates/victory-gpu/src/ambient.rs` | Оценка непрямого света из кадра; в HEAD ещё отсев мадженты |
| `crates/victory-gpu/src/pipeline/make.rs` | Lock-free VEH на краш компилятора AMD, список `warm-bad.txt` |
| `crates/victory-shader/src/bvh.rs`, `docs/fork-ray-tracing.md` | Эталон пересечения луча и статус билдера |
| `crates/victory-shader/src/emit/mod.rs` (`rdna_float`) | Точные float-опкоды RDNA с замером 0.8 ms |

С **`origin/main`** (в рабочем дереве этих файлов нет): `docs/view-heap-limit.md`, `docs/wave64-on-wave32.md`, и описанные в README `main` `VICTORY_HOIST_CLAMPS`, `VICTORY_STRETCH`, `VICTORY_AMBIENT_SKY`.

## 6. Пять отличающих `VICTORY_*` (рабочая копия)

1. **`VICTORY_THIN=1`** — list calls только записываются, восемь потоков их переводят (`crates/victory-gpu/src/list/thin.rs`, включается в `play.ps1` без `-Safe`). В findings: 75 → 68 ms.
2. **`VICTORY_AMBIENT=0.8`** — доля оценки непрямого света; `constant:<level>` — константа Belobug (`ambient.rs`, `play.ps1`). Пока билдер лучей включён, стенд-ин выключен (`docs/fork-ray-tracing.md`).
3. **`VICTORY_CARD_STEPS=2`** — заливки буферов, которым ещё нужны байты на карте, делаются на карте (`README.md`). В `play.ps1` вместе с `VICTORY_RELAY=2`, `VICTORY_JOIN_PARTS=8`, `VICTORY_UPLOAD_AHEAD=1`.
4. **`VICTORY_COMPILER_GUARD`** — по умолчанию включён; `=0` выключает. Ловит access violation компилятора в первых 64 КБ (`amdxc64.dll` на RX 9070 XT) и не роняет процесс (`pipeline/make.rs`). Появился в HEAD, в README fps-таблицы под 9070 нет.
5. **`VICTORY_RDNA_FLOAT`** — биты точных float RDNA; не задан значит все, `0` значит ни одного. На не-RDNA не действует. Замер 18.4 → 17.6 ms (`emit/mod.rs`). Рядом по смыслу `VICTORY_SHOW_AFTER=1`: слот текстуры показывается после upload; device loss «likely fixed, not proven».

На `origin/main` этих пяти имён в том же виде нет. Там отличают другие: `VICTORY_HOIST_CLAMPS` (7), `VICTORY_STRETCH`, `VICTORY_AMBIENT` (0.6) плюс `VICTORY_AMBIENT_SKY` / `VICTORY_AMBIENT_REFLECT` / `VICTORY_AMBIENT_FILE`, `VICTORY_ASYNC_SUBMIT=0` выключает ранний возврат сабмитов.

## 7. Оценки 1–10

Первая цифра — **ветка `rx9070xt` (файлы на диске)**. В скобках — **`origin/main`**, по его README, потому что цифры другие.

| Критерий | rx9070xt | main | Опора |
|---|---:|---:|---|
| Performance claims | 7 | 4 | 6–22 fps по сценам и разбор кадра против заявленных 5–8 fps и «not playable» |
| AMD support | 8 | 8 | 7900 XTX + точечный патч 9070 XT; main целиком про 9070 XT и RGD, других вендоров нет |
| NVIDIA support | 3 | 2 | В своём README тестов NVIDIA нет; замечания про helper/heap унаследованы. Main: «не запускалось на NVIDIA» |
| DXIL / shaders | 8 | 7 | Оптимизации с замером «не окупилось», BVH в DXIL, RDNA float. Main: 25 623 шейдера проходят валидатор, 266 не переводятся |
| Memory layer | 6 | 5 | Узкий sync (dwords, AVX2, карта), но 40–46 ГБ. Main: 22 ГБ, потом ~33 ГБ, VRAM сверх 16 ГБ |
| Diagnostics | 8 | 6 | Replay, `victory warm`, панель F3, DRED `light`. Main: FPS в кадре, хеш под RGD, `VICTORY_SHADER_PATCH` / `SWAP`; replay в дереве main не числится |
| UX / launcher | 5 | 4 | Только `play.ps1`. URL клона смотрит на другой репозиторий. На main скрипта в списке файлов нет |
| Docs | 8 | 7 | findings, replay, ray tracing; статус написан как у форка 7900 XTX. Main: длинный README и два спецдока, без findings |
| Stability claims | 5 | 4 | 41 минута без краша; мерцание, недоказанный фикс device loss, запись кадра убивает сессию. Main: timeout, телефон, лучи снимают устройство, красные тесты |

Итого по рабочей копии: это дерево скорости под **RX 7900 XTX** (автор коммитов `local`, клон в README — avatarmanz) плюс один коммит beloooo под **9070 XT**. Линия `origin/main` — отдельный AMD-форк с более низким fps и своим набором свитчей; переносить из неё надо по README `main`, а не по файлам, которые сейчас открыты.

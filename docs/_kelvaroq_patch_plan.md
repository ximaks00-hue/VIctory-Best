# План переноса патчей kelvaroq в VIctory-Best

Дата сверки: 2026-11-26. Игра не использовалась. Источники — только деревья на диске.

## Базы

| Дерево | Что это | Следствие для `git apply` |
| --- | --- | --- |
| kelvaroq `native/patches/` | Поверх **victory-fork `f85101b6095e8cf3cecf8f0647cc7f5428daa177`** (`kelvaroq/documentation.md`, `kelvaroq/README.md`) | Патчи рассчитаны на этот пин, по порядку |
| `VIctory-Best/engine` | HEAD `4c869e9`: более новый victory-fork + VItoriaBr (`docs/PROGRESS.md`) | Файлы те же (`host.rs`, `draw.rs`, `queue.rs`), но содержимое разъехалось. Патч целиком не ляжет |
| `VIctory-Best/engine-amd` | HEAD `2f3983e`: 7900XTX + Belobug + HEAP_WORKER | `host.rs` разрезан (`host/*.rs`), очередь — `queue/behind.rs`. Патчи kelvaroq применять как diff нельзя |

Измерения kelvaroq (пролог, 3840×2160, RTX 5080, тяжёлый кадр ≥ 3000 draw, 300 с, один сейв). Таблица из `kelvaroq/README.md`:

| Стадия | Медиана | p95 | Средний fps тяжёлых кадров |
| --- | ---: | ---: | ---: |
| После 0001–0037 | ~235 ms | — | — |
| 0038–0040 (до mesh) | 198.3 ms | 312.4 ms | 4.5 |
| 0041–0042 | 119.8 ms | 207.8 ms | 7.3 |
| 0044–0048 | 108.5 ms | 261.5 ms | 7.6 |

Отдельные A/B из того же README: 0044 −7…12 % времени кадра при ≥ 5000 draw и пропажа спайков > 1 с; 0045 медиана 129 → 110 ms; 0046+0048 p95 568 → 262 ms, медиана 115.5 → 108.5 ms. 0062/0063 в эту таблицу не входят: в milestones это «в тестировании», копии «со >100 MB до <8 MB» в первых сценах, без протокола 300 с.

0043 — только имя окна «Kelvaroq». README kelvaroq запрещает имя и логотип в форках. В VIctory-Best не переносить.

---

## 1. Что меняет каждый патч относительно пина `f85101b`

Пути — внутри крейтов victory-fork, как в заголовках `diff --git`.

### 0038 `direct-constants`

Файлы: `crates/victory-gpu/src/draw.rs`, `host.rs`.

- `draw.rs`: `CONSTANT_VIEWS`, `direct_constants()` (`VICTORY_DIRECT_CONSTANTS`, по умолчанию вкл.), `direct_constant()`. Constant view таблицы биндится на GPU-адрес host-копии (`shadow.refresh`), если адрес кратен 256 и диапазон влезает. Иначе прежний fill в upload.
- `host.rs` `fill_ahead`: один глобальный `WAIT` заменён на множество 64 KiB кусков `WAITING`. Комментарий патча: после первого такого fill каждый fill под полётом ждал карту 170–590 ms в прологе.

Символы: `CONSTANT_VIEWS`, `direct_constant`, `fill_ahead::ahead`.

### 0039 `rebar-copies`

Файлы: `host.rs`, `shadow.rs`.

- `Host::rebar_copy`, `REBAR_COPY_BYTES`, `release_rebar_copy`. Host-копия в GPU upload heap (Resizable BAR), CPU пишет напрямую, CPU её не читает (на 5080 чтение ~30 MB/s). Бюджет: десятая часть VRAM и запас под большие копии/RT. Лимит `VICTORY_REBAR_COPIES_MB` (дефолт 2048, потолок 12288, 0 = выкл.).
- `shadow::rebar_copies()` создаёт такую копию для диапазонов, которые шейдеры только читают.
- Тест `rebar_copy_bytes_reach_the_card_and_the_charge_goes_with_the_buffer` помечен `#[ignore]`, нужен GPU upload heap.

### 0040 `async-submit-defaults`

Файлы: `queue.rs`, `queue2.rs`. Только дефолты, логика уже была в пине.

- `behind()`: `VICTORY_ASYNC_SUBMIT` с «вкл. только при `=1`» на «вкл., пока не `=0`». Всё ещё требует `host::late()` и `cuts()`.
- `queue2::bits()`: `VICTORY_QUEUE2` с дефолта 0 на дефолт 3 (оба бита copy engine). `=0` по-прежнему выключает.

### 0041 `mesh-launch-wide-hash`

Файлы: `draw.rs`, `host.rs`, `indirect.rs`, новые `launch.hlsl`, `launch.rs`, `launch_code.rs`, `lib.rs`, `pipeline/host.rs`, `victory-shader` `emit/container.rs`, `emit/mod.rs`, `emit/shader.rs`.

Две независимые вещи в одном патче:

1. **Wide hash.** `card_hash_wide()` (`VICTORY_CARD_HASH_WIDE`, у kelvaroq по умолчанию вкл.). Кусок 64 KiB хеширует группа из 64 потоков, `Dispatch(n)` а не `Dispatch(pieces/64)`. Другой хеш, чем однопоточный `CARD_COMPARE`. `card_compare_dispatch`.
2. **Mesh launch.** Amplification shader (`launch.rs`, `LAUNCH_SPACE = 9`, payload 4 байта) читает indirect mesh record на карте. `draw.rs` для одного record без count buffer зовёт `launch::record` вместо CPU clamp + `DispatchMesh`. Иначе подставляется PSO без launch stage (`Launch::plain`). Тест `mesh_records_are_launched_by_the_amplification_stage` (нужны mesh shaders и `dxc`, иначе return).

Именно эта пара дала 198.3 → 119.8 ms. README kelvaroq отдельно говорит, что clamp+полные ожидания между mesh draw убраны, а хеш идёт 64 потоками на блок.

### 0042 `clamp-merge-counters`

Файлы: `host.rs`, `indirect.rs`, `shadow.rs`. Диагностика, не алгоритм.

- `indirect.rs`: `BOUNDED[5]`, `counted()`, `line()` — сколько clamp-проходов (draw / indexed / dispatch / mesh / с count buffer). Комментарий: два полных ожидания на вызов.
- `shadow::merged_stats()` расширен с 3 до 7 чисел: unwatched, unasked, capped (`VICTORY_MERGE_RUNS`), unsnapped. Строка в `late_line`.

### 0043 `window-name`

Только `host.rs`: класс и заголовок окна `VIctory` → `Kelvaroq`, подпись кадра «dessins/image». Не портировать.

### 0044 `copy-plain`

Файлы: `host.rs`, `lib.rs`, новый `plaincopy.rs`, правка `watch.rs`.

- `copy_mapped` для host-назначения идёт в `read_host`: `plaincopy::copy` (инструкция копирования + SEH на x64), при fault — `ReadProcessMemory`. Title destination всегда через ядро.
- `VICTORY_COPY_PLAIN=0` — старый путь. Счётчики plain/fault/small/cooling/off в строке fps.
- Юнит-тесты в `plaincopy.rs` на отображённую память, без игры.

### 0045 `watch-reservation`

Файлы: `host.rs`, `plaincopy.rs`, `watch.rs`, новый `watch/submission_tests.rs`.

- Поверх 0044: `plaincopy::read(..., kernel)` и `VICTORY_COPY_SMALL` (по умолчанию вкл.). Повтор короткого чтения (< 256 байт) той же страницы пробует plain copy; холодные короткие чтения остаются в ядре. Thread-local `LAST_PAGE` — только номер страницы, не байты.
- `watch.rs`: `VICTORY_WATCH_RESERVATION` (по умолчанию вкл.). Один `GetWriteWatch` на reservation/submission (`ask_reservations`, `reservation`, `can_join`), а не на каждый диапазон. `asks_per_frame`, `VICTORY_WATCH_STATS`.
- Тесты CPU: две run в одной reservation, дыры, гонка с reset, alias, граница аллокации. Игра не нужна.

### 0046 `async-present-frame-waits`

Файлы: `fence.rs`, новый `frame_wait.rs`, `host.rs`, `lib.rs`, `queue.rs`.

- `Held::Present(Box<dyn FnOnce() + Send>)`: present встаёт в линию очереди и возвращается сразу. Сам флаг ещё opt-in (`VICTORY_ASYNC_PRESENT=1`), дефолт включает 0048.
- `fence.rs`: null event при `async_present()` ждёт публикацию (свой event, таймаут 4 ms, сверка mapped fence). Без этого ждущий поток получал `E_NOTIMPL` или блокировался, пока сигнал ещё в очереди подготовки.
- `frame_wait`: часы Work/Idle/Lock/Card/Landing/Fetch/Dependency. Метрики, не алгоритм кадра.

### 0047 `signature-order-lane-masks`

Файлы: `device.rs`, `pipeline.rs`, `pipeline/host.rs`, `victory-shader` `emit/container.rs`, `emit/lower.rs`, `emit/mod.rs`, `emit/wave64_tests.rs`.

Три независимых куска:

1. Слот устройства `0x218`: был второй `unknown_pipeline` (всегда fail), стал `pipeline::cached_compute`. Промах обнуляет out; вызывающий повторяет `0x1f0` с полным контейнером. `0x1c8` остаётся неизвестным и логируется.
2. `container.rs`: порядок строк сигнатуры `(row, col)` → `(row, смещение имени)`. Тест `packed_signature_rows_follow_their_name_offsets` — чистый CPU.
3. `VICTORY_WAVE_ZERO_MASK` (по умолчанию вкл.): пустая маска волн — нули в обеих половинах даже внутри ветки по lane, без ballot. Тест `empty_and_copied_wave_masks_can_be_read_in_a_lane_branch`. Плюс `wave_lanes()` в validation DXIL и лог отказанных стадий.

FPS в README на этот патч не заявлен. Это корректность PSO и масок, не пропускная способность копии.

### 0048 `async-present-default`

Один файл `queue.rs`: `async_present()` с «только `=1`» на «пока не `=0`». Условие то же: `behind()` и `late_free_present()`.

### 0062 `remap`

Файлы: `victory-gpu` `host.rs`, `inplace.rs`, `lib.rs`, новый `remap.rs`, `texture.rs`, `watch.rs`; `victory-hle` `dstorage.rs`, `files.rs`, `mod.rs`, `xmem.rs`, новые `xmem/lazy.rs`, `xmem/lazy/tests.rs`, `xmem/virtual_memory.rs`.

- `VICTORY_LAZY_REMAP=1` (выкл. по умолчанию): гостевые виды на одну секцию. `remap::pieces` переводит VA в host-срез; `copy_mapped` / `read_into` / `write_mapped` копируют `ptr::copy` по переведённым кускам. Пересечение с remap и title destination: снимок источника в `Vec`, затем запись (alias через разные VA).
- `xmem/lazy.rs`: fault handler, `prepare`, `materialise`. Тесты lazy — CPU, без D3D.

### 0063 `uma`

Файлы: `host.rs`, новый `host/uma.rs`, `host/relay_patch.rs`, `inplace.rs`, `inplace/pool.rs`, `lib.rs`, `memory.rs`, новый `memory/pool.rs` и `tests.rs`, `shadow.rs`, `tiles.rs`, `xmem.rs`.

- `VICTORY_UMA=1` (выкл.). `Step::PoolRead`, `Deferred::direct` / `direct_read`: прямой GPU-читатель держит heap живым и блокирует submit, если полёт пишет тот же диапазон (`WHY_READ`).
- `uma::prepare_directory`, `bind_constants`. `private_reads` / `VICTORY_UMA_PRIVATE`, константы отдельно `VICTORY_UMA_PRIVATE_CBV=1`. Пул: `uma_pool`, `VICTORY_UMA_POOL_OPEN_MB`, `VICTORY_UMA_POOL_COMMIT_MB`, `PoolCommit`.
- Тесты с `#[ignore]` требуют diagnostics + WARP + `VICTORY_UMA=1`. Есть и обычные CPU-тесты (`private_opening_counts_both_edge_pages_and_refuses_overflow`).

Соседи, не в объёме порта, но важны как контекст: 0049 `xcl-fixes`, 0060 `victory-port` (другой порт, не эти патчи), 0061 `no-draw`, 0064 `monitor` (лаунчер, не движок).

---

## 2. Что уже есть в HEAD

Поиск по отличительным символам. «Есть» значит поведение или символ уже в дереве, патч kelvaroq целиком не нужен. «Частично» — тот же рычаг, другой дефолт или другой код.

### `engine` (NVIDIA, `4c869e9`)

| Патч | Вердикт | Доказательство |
| --- | --- | --- |
| 0038 direct constants | **нет** | Нет `CONSTANT_VIEWS` / `direct_constant`. `fill_ahead::on()` всё ещё глобальный (`engine/crates/victory-gpu/src/host.rs` около строк 3534 и 3552) |
| 0039 rebar copies | **нет как у kelvaroq** | Есть `Host::gpu_upload` / `gpu_upload_buffer` (`host.rs` ~9955) и вызов из `shadow.rs` ~478. Нет `rebar_copy`, `REBAR_COPY_BYTES`, `VICTORY_REBAR_COPIES_MB` |
| 0040 async submit | **код есть, дефолт выкл.** | `behind()` требует `VICTORY_ASYNC_SUBMIT=1` (`queue.rs` ~490). `cuts()` уже по умолчанию вкл. (`queue.rs` ~232). `relay()` по умолчанию вкл. (`shadow.rs` ~859), поэтому `late()` на стадии 3 без явного `VICTORY_LATE_WAIT`. Переключение дефолта реально включает поток |
| 0040 queue2 | **код есть, дефолт 0** | `queue2.rs` ~78: `unwrap_or(0)` |
| 0041 wide hash | **есть, дефолт выкл., другой шейдер** | `card_hash_wide()`, `CARD_COMPARE_WIDE`, `VICTORY_CARD_HASH_WIDE=1` (`host.rs` ~2494–2576). Комментарий: PR victory-fork #1014 (martindevbr), «в игре на этом дереве ещё не гоняли». Дефолт kelvaroq — вкл. Хеш не совпадает с однопоточным; включать только осознанно |
| 0041 mesh launch | **нет** | Нет `launch.rs` / `LAUNCH_SPACE`. `draw.rs` ~3604 по-прежнему `DispatchMesh(x, 1, 1)` |
| 0042 merge give-up | **есть в другом виде** | `MERGE_GAVE_UP` / `merge_gave_up()` (`shadow.rs` ~1955–1964) и строка в `late_line` (`host.rs` ~4623). Четыре причины те же: не watched, нет ответа, cap `VICTORY_MERGE_RUNS`, нет снимка |
| 0042 clamp counters | **нет** | Нет `BOUNDED` и строки «indirect calls clamped» |
| 0043 | не переносить | — |
| 0044 plain copy | **модуль есть, дефолт выкл., API старее 0045** | `lib.rs` `mod plaincopy`. `plaincopy.rs`: `VICTORY_COPY_PLAIN=1` чтобы включить. `host.rs` ~8987: `plaincopy::copy(...) \|\| read(...)`. Нет `VICTORY_COPY_SMALL` / `LAST_PAGE` |
| 0045 reservation | **нет** | `watch.rs` имеет `ask_once` / `VICTORY_ASK_ONCE` (дефолт вкл., комментарий run 81). Нет `VICTORY_WATCH_RESERVATION`, `ask_reservations`, `asks_per_frame`. Это другой батчинг (один ask на submission по списку диапазонов), не один ask на reservation |
| 0046/0048 async present | **путь есть, дефолт выкл., null-fence нет** | `Held::Present(ID3D12Resource, u32, u64)` и `VICTORY_ASYNC_PRESENT=1` (`queue.rs` ~61–113). Это не `Box<dyn FnOnce>` из 0046. `fence.rs` ~99–116: null event при `late()` зовёт `settle_for_fence`, иначе `E_NOTIMPL`. Нет `frame_wait.rs` |
| 0047 signature order | **закрыто иначе, патч не накладывать** | `emit/container.rs` ~91–95: порядок консоли сохранён (VItoriaBr `c0b60a0`), сортировки нет. Плюс `reconcile_row_interp` в `emit/shader.rs`. Сортировка kelvaroq `(row, name offset)` с этим конфликтует |
| 0047 slot 0x218 | **нет** | `device.rs` ~441: оба слота `unknown_pipeline`. `cached_compute` нет |
| 0047 zero mask | **нет** | Нет `VICTORY_WAVE_ZERO_MASK`. Свой путь масок: `LANE_MASK`, `VICTORY_WAVE_OWN_BITS` в `emit/lower.rs` |
| 0062 remap | **нет** | Нет `remap.rs`, `VICTORY_LAZY_REMAP` |
| 0063 UMA | **нет** | Нет `uma.rs`, `VICTORY_UMA`, `PoolRead`. `docs/PROGRESS.md`: PORT_* на `engine/` сознательно не переносили |

### `engine-amd` (`2f3983e`)

| Патч | Вердикт | Доказательство |
| --- | --- | --- |
| 0038 | **нет** | Нет `direct_constant` / `fill_ahead` |
| 0039 | **нет** | Нет `rebar_copy` |
| 0040 submit | **код есть, дефолт выкл., другая очередь** | `queue/behind.rs`: идея с commit `f85101b`, но одна линия на все очереди и present уже стоит в ней. `on()` включает только `VICTORY_ASYNC_SUBMIT=1` или `list::thin::wanted()` (~654) |
| 0040 queue2 | **не тот файл** | Отдельного дефолта `unwrap_or(3)` в стиле kelvaroq нет в том же `queue2.rs` (модуль fork туда не копировался как есть) |
| 0041 wide hash | **вшит, переключатель не нужен** | `host.rs` `CARD_COMPARE` ~2142: `[numthreads(64,1,1)]`, `SV_GroupID`, 64 потока на кусок — единственный шейдер. `host/torn.rs` тест `the_wide_hash_is_the_plain_one` сверяет CPU-модель. Порт wide-hash половины 0041 вреден: другой хеш сломает уже записанные карточки |
| 0041 mesh launch | **нет** | `draw.rs` ~3369: `DispatchMesh(x.min(65_535), 1, 1)`. Упоминания amplification — номера стадий шейдера (`pipeline.rs`), не launch PSO |
| 0042 | **нет** | Нет `MERGE_GAVE_UP` и clamp-счётчиков |
| 0044 | **нет модуля** | `plaincopy` в дереве не объявлен |
| 0045 | **нет** | `watch.rs` большой и про placeholder/reservation в смысле VirtualAlloc, не про `VICTORY_WATCH_RESERVATION` |
| 0046/0048 | **present уже в линии submit, флага `VICTORY_ASYNC_PRESENT` нет** | `behind.rs` шапка: present стоит в той же линии. Пока `on()` ложен, present синхронный. `fence.rs` ~106–124 по-прежнему `E_NOTIMPL` на null event |
| 0047 signature | **уже сортировка kelvaroq** | `emit/container.rs` ~100–118: комментарий «sorted by register, then name offset», ключ `(row, offsets[i])` |
| 0047 slot 0x218 | **нет** | `device.rs` ~452–455: оба слота `unknown_pipeline` |
| 0047 zero mask | **нет** | Есть `needs_every_lane` (`emit/lower.rs`, `emit/mod.rs`), нет `VICTORY_WAVE_ZERO_MASK` |
| 0062 | **нет этого механизма** | Нет `VICTORY_LAZY_REMAP`. Есть другой приём: `port.rs` + `xmem.rs` `LOW_RESERVATIONS` / `arrange` — одна 32-битная graphics reservation (~185 MB) становится одним heap. Это не перевод произвольных копий |
| 0063 | **пересекается с PORT, не то же самое** | `port.rs`: `VICTORY_PORT_CONSTANTS` (выкл.). Heap на втором виде секции, без upload/hash/fetch для этого кольца констант. UMA kelvaroq шире (private pages, pool, `PoolRead`, блок submit). `docs/PROGRESS.md` оставляет PORT только на AMD |

---

## 3. Приоритет: ожидаемый FPS против риска слияния

Оценки FPS — только из таблицы kelvaroq на RTX 5080. На 7900 XTX / 9070 XT те же миллисекунды не обещаны: wide hash там уже в шейдере сравнения, PORT уже снимает часть копий констант. Риск — насколько файл в HEAD не похож на пин `f85101b`.

| Приоритет | Патч | Куда | Ожидаемый эффект | Риск |
| --- | --- | --- | --- | --- |
| 1 | 0041 только mesh launch | оба, сначала `engine` | Основная доля 198 → 120 ms. На AMD wide hash уже есть, остаётся снятие CPU clamp mesh | Высокий: `draw.rs`, `pipeline/host.rs`, новый PSO, root signature space 9. На AMD `draw.rs` другой (clamp 65535 уже в вызове) |
| 2 | 0040 дефолт submit, не queue2 | `engine` сразу (условия `late`+`cuts` уже истинны). На AMD — дефолт `behind::on`, не патч файла | Kelvaroq закладывает это в базу 198 ms (с ~235). На AMD present уедет вместе с submit | Средний на NVIDIA (путь уже в `queue.rs`). На AMD средний: одна линия, другой жизненный цикл |
| 3 | 0045 reservation + хвост 0044 (`COPY_SMALL`) | сначала `engine` | 129 → 110 ms поверх plain copy. На AMD модуля plaincopy нет, выигрыш может быть больше, и конфликт `watch.rs` тоже больше | Высокий в `watch.rs` (оба дерева уже со своим ask). Тесты CPU снижают риск логики |
| 4 | 0044 включить существующий plain copy | только `engine` | Меньше, чем полный 0044 kelvaroq: модуль уже есть, выключен. Полный SEH-путь kelvaroq не копировать поверх, пока не сравнены fault-семантики | Низкий, если только дефолт `VICTORY_COPY_PLAIN`. Средний, если заменять `plaincopy.rs` |
| 4b | 0044 как новый модуль | `engine-amd` | Там plain copy нет; 7–12 % — верхняя оценка с 5080 | Средний: точка врезки — `copy_mapped` в разрезанном `host.rs` |
| 5 | 0038 direct constants + куски `fill_ahead` | оба, сначала `engine` | Входит в пакет 235 → 198 ms, не измерен отдельно. Убирает глобальный wait всех fill | Высокий: `draw.rs` на NVIDIA уже с `SLOT_VIEWS` (`docs/_vitoriabr_port.md`) |
| 6 | 0046 null-fence, затем 0048 дефолт | `engine`: не заменять `Held::Present`, добавить ожидание null event и включить существующий флаг. AMD: null event в `fence.rs`, дефолт `behind`, отдельный `VICTORY_ASYNC_PRESENT` не вводить | Хвост хвоста: медиана −7 ms, p95 −300 ms на 5080, после того как submit уже сзади | Средний. Включать present раньше null-fence нельзя: `fence.rs` обоих деревьев отвечает `E_NOTIMPL` |
| 7 | 0040 бит queue2 = 3 | только `engine`, после submit | Не отделён измерениями от 0038–0039. Copy engine может убрать копии с direct queue | Средний/высокий: неверная зависимость очередей. На AMD не переносить вслепую |
| 8 | 0039 rebar | `engine`, если пресет NVIDIA с upload heap | Не отделён. Имеет смысл, когда 0038 не покрыл копию (не кратно 256 / не влезает) | Средний: бюджет VRAM рядом с уже существующим `gpu_upload_buffer` |
| 9 | 0047 cached_compute + zero mask | оба. Сигнатуру не трогать | FPS не измерен. Меньше тихих пропусков PSO и неверных масок | Средний в `lower.rs` (оба дерева уже со своими ballot). Сигнатура: на NVIDIA уже VItoriaBr, на AMD уже сортировка kelvaroq |
| 10 | 0042 счётчики clamp | по желанию, `engine` | 0 fps. Give-up merge уже логируется | Низкий |
| 11 | 0062 затем 0063 | только после 1–6 и только дизайном, не `git apply`. NVIDIA раньше AMD | Потенциально большая доля кадра (тезис kelvaroq: синхронизация памяти ~2/3 тяжёлого кадра), **не подтверждено** их же таблицей 300 с | Очень высокий. AMD: не класть поверх `port.rs` |

Не делать: 0043; wide-hash половину 0041 на AMD; сортировку сигнатур 0047 на NVIDIA; замену `Held::Present` в `engine/queue.rs` телом 0046.

---

## 4. Следующие шаги

Патчи не применять командой `git apply`. Переносить функции. После каждого шага — `cargo check` из каталога движка (см. §5), без игры.

### Шаг A — `engine`, mesh launch из 0041

Взять из патча только `launch.hlsl`, `launch.rs`, `launch_code.rs`, куски `draw.rs` (`DispatchMesh` и indirect mesh при `max == 1` без count) и `pipeline/host.rs` (`Launch`, `plain()`, смена сигнатуры `mesh_pipeline`).

Не трогать блок `CARD_COMPARE` / `card_hash_wide`: он уже в `engine/crates/victory-gpu/src/host.rs`. Если понадобится дефолт kelvaroq, это одна строка `is_none_or(|v| v != "0")` в `card_hash_wide`, отдельным коммитом и с пониманием, что хеш другой (комментарий в том же файле около строки 2563).

Горячие места:

- `engine/crates/victory-gpu/src/draw.rs` около 3604 и путь indirect mesh. Там же биндинг `SLOT_VIEWS`.
- `engine/crates/victory-gpu/src/pipeline/host.rs` — сигнатура `mesh_pipeline` в HEAD не совпадёт с хунком патча (патч добавляет аргумент amplification bytecode и `MeshState`).
- `victory-shader/src/emit/mod.rs` — константа `LAUNCH_SPACE`. Не переписывать `container.rs`.

Флаг на первый прогон: выключено, пока тест `mesh_records_are_launched_by_the_amplification_stage` не зелёный. В патче отдельного `VICTORY_MESH_LAUNCH=0` нет: ветка включается наличием `p.launch`. Имеет смысл завести такой выключатель при порте, чтобы бинарник без флага совпадал с сегодняшним `DispatchMesh`.

### Шаг B — `engine`, дефолт submit (0040), queue2 не трогать

В `engine/crates/victory-gpu/src/queue.rs` `behind()`: условие `is_some_and(|v| v == "1")` заменить на `is_none_or(|v| v != "0")`, как в патче. `late()` и `cuts()` уже истинны при дефолтном relay.

`engine/crates/victory-gpu/src/queue2.rs` оставить `unwrap_or(0)`, пока нет A/B copy queue на этом дереве.

### Шаг C — `engine`, 0045 в существующий `watch.rs`

Не заменять `ask_once`. Вставить `ask_reservations` в путь, который сейчас зовёт `GetWriteWatch` по каждому диапазону (`watch.rs`, `ask_kernel` около 350 и 429). Сохранить `VICTORY_WATCH_RESERVATION=0` как возврат к сегодняшнему ask.

Из 0044/0045 в `plaincopy.rs` переносить только hint страницы для чтений < 256 байт, если текущий `copy()` уже ловит fault. Сначала прочитать `engine/crates/victory-gpu/src/plaincopy.rs` целиком и сверить с патчем: API kelvaroq после 0045 — `read(src, dst, len, kernel)`, у HEAD — `copy(to, from, len) -> bool`.

Дефолт `VICTORY_COPY_PLAIN` на NVIDIA можно перевернуть отдельно, после того как тесты plaincopy в HEAD зелёные. Это не замена модуля.

### Шаг D — `engine`, null event, потом дефолт present

В `engine/crates/victory-gpu/src/fence.rs` в ветке `event.is_null()` при уже включённом async present ждать так, как 0046 (свой event, таймаут, чтение значения fence), и не звать `settle_for_fence`, если сигнал ещё в линии подготовки.

Дефолт `async_present()` менять только после этого. Существующий `Held::Present(resource, state, frame)` оставить: семантика «один кадр впереди, иначе старый путь» в `queue.rs` ~88–92 уже описана и измерена fork (run 225), она не совпадает построчно с 0046.

`frame_wait.rs` — по желанию, на метрики. На FPS не влияет.

### Шаг E — `engine`, 0038

Точка врезки констант — матч `View::Constant` в `draw.rs`. Сверить с биндингом `SLOT_VIEWS` (`docs/_vitoriabr_port.md`): direct constant не должен подменять root SRV таблицы видов.

`fill_ahead` в `host.rs` менять с глобального `on()` на множество кусков. Это соседний, но отдельный коммит: его легко откатить, если картинка констант разъедется.

### Шаг F — `engine-amd`, то же по смыслу, другие файлы

1. Mesh launch в `engine-amd/crates/victory-gpu/src/draw.rs` (~3369) и местный `pipeline/host.rs`. Wide hash не копировать.
2. Дефолт `queue/behind.rs` `on()` с `=1` на «пока не 0». Present отдельным флагом не заводить: он уже в линии. Перед дефолтом — null event в `engine-amd/crates/victory-gpu/src/fence.rs`.
3. Plain copy новым модулем в точку `copy_mapped` (файл `host.rs` этого дерева, не путать с `host/card_steps.rs`).
4. Reservation — хирургически в `engine-amd/crates/victory-gpu/src/watch.rs`. Файл уже про другие reservation (placeholder). Имена функций патча (`reservation`, `can_join`) пересекаются по смыслу с чужим кодом; назвать явно (`watch_reservation`).
5. `cached_compute` на слот `0x218` в `device.rs`. `container.rs` не менять: сортировка по смещению имени уже там.
6. `VICTORY_WAVE_ZERO_MASK` в `emit/lower.rs` только если тест патча не противоречит `needs_every_lane`.

### Шаг G — 0062/0063 не мержить

На AMD сначала записать, какой трафик `port.rs` уже не копирует (кольцо констант в 185 MB heap) и какой остаётся (всё вне `LOW_RESERVATIONS`). UMA kelvaroq это не заменяет и не должна включаться вместе с `VICTORY_PORT_CONSTANTS` без разбора `direct_read` против in-place heap.

На NVIDIA PORT нет. Имеет смысл эксперимент 0062 (`VICTORY_LAZY_REMAP=1`, выкл. по умолчанию) только после того, как 0045 снизил число `GetWriteWatch`. Иначе remap и reservation правят один `copy_mapped`.

0039 (rebar) и 0047 (zero mask, cached compute) — после A–D, отдельными коммитами. 0042 clamp-счётчики — если понадобится увидеть, сколько не-mesh indirect ещё ждёт CPU; на `engine` give-up merge уже печатается.

Горячие файлы, куда сойдутся почти все патчи:

- `engine/crates/victory-gpu/src/host.rs` (0038 fill_ahead, 0039, 0044 copy_mapped, 0046 метрики, 0063)
- `engine/crates/victory-gpu/src/draw.rs` (0038 и 0041, уже с VItoriaBr)
- `engine/crates/victory-gpu/src/watch.rs` и `engine-amd/.../watch.rs` (0045)
- `engine/crates/victory-gpu/src/queue.rs` против `engine-amd/.../queue/behind.rs` (0040, 0046, 0048)
- `engine-amd/crates/victory-hle/src/modules/xmem.rs` (0062/0063 против `arrange` / `LOW_RESERVATIONS`)

---

## 5. Что проверить без файлов игры

Оба движка — обычные cargo-проекты Windows. Нужны stable Rust x64 и MSVC (в `docs/PROGRESS.md` уже отмечены Rust 1.98 и VS 2022 BuildTools). Исполняемый файл игры, сейвы и кэш шейдеров не нужны.

Из каталога движка:

```powershell
cd "d:\GTA 6 inD3X\VIctory-Best\engine"
cargo check -p victory-shader -p victory-gpu -p victory-hle --offline
cargo test -p victory-shader --lib --offline
```

То же для `engine-amd`. `--offline` уместен, если `Cargo.lock` уже полный; если реестр нужен, убрать флаг. `cargo check` ловит несовпадение сигнатур после ручного порта. Он не ловит неверный хеш и неверный порядок барьеров.

Тесты, которые живут в самих патчах и не требуют игру:

| Что | Где окажется после порта | Нужен GPU? |
| --- | --- | --- |
| `packed_signature_rows_follow_their_name_offsets` | `victory-shader` `emit/container.rs` | Нет. На AMD тест уже должен быть зелёным без порта. На NVIDIA этот тест **не добавлять**: порядок строк другой (VItoriaBr) |
| `empty_and_copied_wave_masks_can_be_read_in_a_lane_branch` | `emit/wave64_tests.rs` или `lower.rs` | Нет |
| `cached_compute_miss_falls_back_to_the_compute_container` | `pipeline.rs` | Нет, если тест только обнуляет out |
| Тесты `watch/submission_tests.rs` (reservation, дыры, alias) | `victory-gpu` | Нет, `VirtualAlloc` |
| Тесты `plaincopy` (fault, unmap, короткие чтения) | `plaincopy.rs` | Нет |
| `mesh_records_are_launched_by_the_amplification_stage` | `pipeline/host.rs` | Да, mesh shaders + `dxc`. В патче при отсутствии host тест выходит без ошибки. Это не доказательство правильности шейдера игры |
| `rebar_copy_bytes_reach_the_card...` | `host.rs` | Да, `#[ignore]`, upload heap |
| UMA `warp_*` | `host/uma.rs`, `memory/pool/tests.rs` | WARP + `#[ignore]` + `VICTORY_D3D12_WARP=1`. Без игры, но с D3D12 |
| CPU-тест границ UMA `private_opening_counts_both_edge_pages...` | `inplace.rs` | Нет |
| Тесты `xmem/lazy/tests.rs` | `victory-hle` | Нет, если не трогают устройство |

Уже существующие тесты HEAD, которые обязаны остаться зелёными и которые порт легко ломает:

- `engine`: `emit::shader::tests::reconcile_row_interp_matches_constant_and_used_siblings` (его уже гоняли, `docs/_test_shader_eng.txt`)
- `engine`: тесты `plaincopy` и `watch`, если меняется API `copy`
- `engine-amd`: `host::torn::tests::the_wide_hash_is_the_plain_one` — регрессия, если кто-то подменит `CARD_COMPARE`
- `engine-amd`: тесты `port` / `xmem` на `LOW_RESERVATIONS`, если когда-нибудь трогать 0062

Команда на узкий прогон после шага C:

```powershell
cargo test -p victory-gpu --lib watch -- --test-threads=8
cargo test -p victory-gpu --lib plaincopy
cargo test -p victory-shader --lib
```

Имена фильтров подстроить под фактические модули после переноса. `cargo test -p victory-gpu` целиком на Windows поднимает устройство в части тестов и пропускает их, если адаптера нет; это всё ещё не прогон игры.

Что этими командами не проверяется: медиана кадра, p95, дроп mesh, корректность картинки, TDR на 9070. Для этого нужен прогон с игрой по протоколу `docs/bench.md`. До него дефолты 0040/0048/0045 держать за флагом «вкл. пока не 0», чтобы откат был переменной среды, а не откатом коммита.

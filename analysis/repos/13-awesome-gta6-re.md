# awesome-gta6-reverse-engineering — отчёт

Источник: [ahmet-dedeler/awesome-gta6-reverse-engineering](https://github.com/ahmet-dedeler/awesome-gta6-reverse-engineering) · ~784★ · CC0 · HTML/Markdown index · pushed 2026-11-26.

## Идентичность

Кураторский **awesome-list**: RPF9 explorers, TTPF/ADAT/BCPack tools, format docs, Scarlett/PS5 translation layers, **секция VIctory forks**. Не runtime.

## Польза для Best

| Секция | Ценность |
|---|---|
| **VIctory forks** | Карта доноров + self-reported FPS; сверка с нашим SOURCES |
| **Console translation layers** | PercyScarlett / ScarlettPort / xcl / OpenScarlett — уже разобраны; Leonida DMCA context |
| **Texture / BCPack** | `bcpack-rs`, GPU HLSL decoders — для asset tooling, не для merge GPU crate |
| **RPF9 explorers** | Dump inspection (PercyStar, SixNG, forge9) — вне product Play path |
| **Glossary / safety** | Анти-malware / «нет zip-установщиков» — полезно продукту |

## Кандидаты, которых ещё нет в Best donors (watch)

| Repo | Почему смотреть | Порт? |
|---|---|---|
| [myokex/victory-amd](https://github.com/myokex/victory-amd) | Fixes reused by many; water / write-tracking credit in klbf | Surgical GPL-3 if gaps vs engine-amd |
| [zm0kiemedia/Neptune_VI](https://github.com/zm0kiemedia/Neptune_VI) | CPU check of indirect draws; ocean copy-back | Diff vs Best indirect / water |
| [LooperSalty/AnyXboxX](https://github.com/LooperSalty/AnyXboxX) | Pins Neptune; water height; ~14 fps claims | Meta + water credit chain |
| OpenScarlett (CE / californiaAlmonds) | Другой стек (C++) | Reference only |

Уже в контуре Best: victory-fork, 7900XTX, Belobug, DexNom, kelvaroq, VItoriaBr, Marvisak, cool_fox, PercyScarlett, ScarlettPort, klbf-lab, xcl (ref).

## Вердикт

| Действие | |
|---|---|
| Code merge | **Нет** (это индекс) |
| Register | Watchlist / discovery; pin URL in SOURCES notes |
| Next | При необходимости clone `victory-amd` + `Neptune_VI` для water/indirect gap audit |

**Итог:** лучший публичный каталог экосистемы; канал discovery, не донор кода.

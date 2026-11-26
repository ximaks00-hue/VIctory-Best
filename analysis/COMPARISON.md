# Сравнительная матрица (по отчётам 8 агентов)

Оценки 1–10 — сила **доказательств в репозитории**, не маркетинг. Метрики FPS — self-reported из README/docs.

Агенты: [7900XTX](4e23a038-a96f-43c8-adbf-ad3301bd4b1e) · [Belobug](3273d7ee-14b9-465e-b6a1-9354e8f25ce0) · [DexNom](12b6078d-accf-47c3-bda9-2690ecb37890) · [kelvaroq](57267e14-cd99-46fb-834c-05c54e9537fa) · [victory-fork](182acb1f-621c-4d54-a375-27aef321c166) · [VItoriaBr](ff16a1f1-412b-43e2-acf9-61143877b08d) · [Marvisak](39c219ed-f2e3-4ec8-8f38-64b1416694f6) · [xcl](763600f6-f309-4a9d-83d3-584ac3d6fbc4)

## Executive summary

Семейство VIctory (1–7) — один рантайм Xbox Series → Windows D3D12 для одного тайтла. XCL — независимый мульти-игровой слой (GPL-2.0).

**Лучшие заявленные FPS мира среди VIctory-форков:** avatarmanz ~19 fps (7900 XTX, патчи PORT, RT off) и Belobug-линия ~19–22 fps на лодке; kelvaroq ~10 fps @ 4K (RTX 5080) с лучшим протоколом A/B; victory-fork ~8–9.5 fps (RTX 4070) с лучшей диагностикой; DexNom ~1.1–1.3 fps City **с RT+FSR** (другая нагрузка). Upstream Marvisak ~1 fps.

**Главный потолок у всех:** sync двух копий памяти (CPU/GPU), не сама игра (kelvaroq quantifies ~100 ms overhead).

## Заявленный статус мира

| Repo | GPU стенд | World FPS (заявлено) | Стабильность | Отличие |
|---|---|---|---|---|
| **7900XTX** | RX 7900 XTX | ~19 fps (53 ms) city + PORT | не доказана долго | Renderer patches (constants/descriptors in-place) |
| **Belobug** | 7900 XTX / main: 9070 XT | 6–22 / 5–8 fps | 41 мин / timeout | VRAM eviction, compiler VEH, hoist clamps (main) |
| **DexNom** | 7900 XTX + FSR 4.1.2 + RT | ~1.1–1.3 fps City warm | «stable baseline» + чёрные материалы | Setup.cmd, FSR Quality 4K, RT builders |
| **kelvaroq** | RTX 5080 @ 4K | ~7–10 fps prologue | 36 мин внешний тест | Memory-layer thesis, GUI launcher, patches 0041–0048 |
| **victory-fork** | RTX 4070 | 8–9.5 fps boat | device loss 30–50 мин | Measured switches + diagnostics runs |
| **VItoriaBr** | RTX 5060 Ti | 4–6 fps main (22 exp.) | «не stable» | NVIDIA PSO 98.5%, PT docs, merges |
| **Marvisak** | RX 6700 XT | ~1 fps | TDR не исключён | Upstream foundation |
| **xcl** | RTX 5090 (newer game) | ~5 fps 3D / 30 menus | 4 named games OK | Multi-game, UMA windows, 370+ tests |

## Scorecard (агентские оценки)

| Ось | 7900XTX | Belobug* | DexNom | kelvaroq | victory-fork | VItoriaBr | Marvisak | xcl |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Performance | 6 | 7 | 4 | 6 | 6 | 5 | 2 | 4 |
| AMD | 8 | 8 | 8 | 2 | 2 | 4 | 7 | 8 |
| NVIDIA | 3 | 3 | 2 | 7 | 8 | 8 | 3 | 6 |
| DXIL/shaders | 8 | 8 | 8 | 6 | 7 | 8 | 7 | 8 |
| Memory | 4 | 6 | 6 | 5 | 6 | 6 | 6 | **8** |
| Diagnostics | 8 | 8 | 7 | 7 | **9** | 8 | **9** | **9** |
| UX/launcher | 5 | 5 | 7 | **8** | 3 | 4 | 4 | 5 |
| Docs | 8 | 8 | 7 | 8 | 8 | 8 | 7 | 8 |
| Stability | 4 | 5 | 5 | 5 | 4 | 4 | 4 | 6 |

\*Belobug: оценки для рабочей копии `rx9070xt` (не `origin/main`).

## Кто в чём лучший

| Категория | Победитель | Почему |
|---|---|---|
| Сырой FPS без RT (AMD) | **7900XTX / Belobug** | ~19 fps city/boat на 7900 XTX; PORT_CONSTANTS/DESCRIPTORS |
| Протокол измерений FPS | **kelvaroq** + **victory-fork** | A/B heavy-frame tables; numbered diagnostic runs |
| NVIDIA playability path | **victory-fork** / **VItoriaBr** / **kelvaroq** | 4070 / 5060 Ti / 5080 с конкретными fps |
| AMD + FSR + RT product UX | **DexNom** | Setup.cmd, shortcuts, FSR 4.1.2 Quality 4K |
| Shader/PSO coverage evidence | **VItoriaBr** (+ DexNom numbers) | 25 344 PSO на Blackwell, категории валидатора |
| Diagnostics culture | **victory-fork** / **Marvisak** / **xcl** | run logs, diag profile, report.json |
| GUI launcher | **kelvaroq** | WPF, hardware profiles, i18n, updates |
| Architecture foundation | **Marvisak** | crate map, HLE, asset policy |
| Memory architecture idea | **kelvaroq** (thesis) + **xcl** (UMA windows) | remove copy-loop / shared heaps — разные лицензии |
| Multi-game maturity | **xcl** | 4 named titles playable/working |
| Longest AMD session claim | **Belobug** | 41 min no crash |

## Feature matrix (портируемые куски)

| Feature | 7900 | Belobug | DexNom | kelv | fork | Br | Marv | xcl* |
|---|:---:|:---:|:---:|:---:|:---:|:---:|:---:|:---:|
| PORT_CONSTANTS/DESCRIPTORS | ● | ◐ | | | | | | |
| THIN / async submit | ● | ● | | ◐ | ● | ◐ | | |
| HEAP_WORKER / LOOKUP_CACHE | | | | | ● | | | |
| TEXTURE_BACK (water) | | | | | ● | ◐ | | |
| Ambient stand-in | ● | ● | ● | | | ● | | |
| FSR PC upscaler path | | | ● | | | | ◐ | ● |
| Title RT builders | ◐ | ◐ | ● | | ◐ | ◐ | | ● |
| Mesh amplification patch | | | | ● | | | | |
| Write-watch / in-proc copy | | | ● | ● | ● | ● | ● | |
| UMA / shared heap windows | | | | ◐ | | | | ● |
| Wave64→wave32 | ◐ | | | ◐ | ◐ | ● | ◐ | ● |
| Setup / GUI launcher | ◐ | ◐ | ● | ● | | | | ◐ |
| Published diag runs | ◐ | ◐ | ◐ | ● | ● | | ● | ● |

\*xcl — только идеи/реимплементация (GPL-2.0).

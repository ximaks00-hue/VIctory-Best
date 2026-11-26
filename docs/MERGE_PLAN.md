# План сборки лучшего продукта (VIctory-Best)

## Рекомендуемая база (обновлено)

Деревья **сильно разошлись** (`host.rs` / `draw.rs`): cherry-pick PORT→fork и HEAP_WORKER→7900XTX дают конфликты. В `VIctory-Best` временно **два движка**:

| Path | Base HEAD | Use |
|---|---|---|
| `engine/` | victory-fork `f6a09d3` | NVIDIA Best |
| `engine-amd/` | VIctory-7900XTX `9576c45` | AMD Best (+ optional PORT) |

Оркестрация: `scripts/play-best.ps1`, `scripts/build-best.ps1`.

Upstream `Marvisak/VIctory` — эталон API, не база продукта (~1 fps).

## Продуктовый профиль

Цель v0: **стабильные ≥15 fps** в prologue/first mission на mid-high PC, dual-vendor пресеты (AMD FSR / NVIDIA no-RT ambient), GUI launcher, измеримый A/B.

Не цель v0: полный RT GI, DLSS/FG, 30 fps open world, multi-game (это зона xcl).

## Очередь переноса (приоритет)

### P0 — фундамент (неделя 1)

| Из | Что | Зачем |
|---|---|---|
| victory-fork | дерево целиком как base | NVIDIA path + diag |
| Marvisak | свежие upstream PR (depth bounds, shader fixes) | не отставать от корня |
| victory-fork | дефолт-пресет: `HEAP_WORKER=1`, `LOOKUP_CACHE=1`, `TEXTURE_BACK=1`, `SHADER_OPT` | измеренный +40% / вода / −14 ms |

### P1 — FPS на AMD (неделя 1–2)

| Из | Что | Зачем |
|---|---|---|
| 7900XTX | `PORT_CONSTANTS`, `PORT_DESCRIPTORS` (+ loader sites) | 57–75 → ~53 ms city |
| 7900XTX / Belobug | `THIN`, `CARD_STEPS`, `JOIN_PARTS`, ambient settle | submit path |
| Belobug HEAD | VRAM eviction thresholds, `COMPILER_GUARD` VEH | 9070 XT / driver crashes |
| Belobug main (fetch) | `HOIST_CLAMPS`, `STRETCH` если воспроизводятся | GPU/copy-back |

### P2 — NVIDIA паритет (неделя 2)

| Из | Что | Зачем |
|---|---|---|
| VItoriaBr | SLOT_VIEWS, signature reconcile, wave32 mesh/LDS barriers | PSO 98.5% на Blackwell |
| VItoriaBr | Shadow state tracking / barrier fixes | Debug Layer clean |
| VItoriaBr / fork | anti-TDR chunking, DRED=faults | device removal 30–50 мин |
| kelvaroq | patches 0041 (mesh launch), 0044–0048 (copies/async present) | −40% heavy median на 5080 |

### P3 — продукт UX (неделя 2–3)

| Из | Что | Зачем |
|---|---|---|
| kelvaroq | launcher (hardware detect → auto `VICTORY_*`) | единственный зрелый GUI |
| DexNom | `Setup.cmd`, Start-menu shortcuts, `%LOCALAPPDATA%` layout | one-click AMD path |
| DexNom | FSR Quality 4K preset + `--no-rt` NVIDIA recipe | dual-vendor profiles |
| 7900XTX | `play.ps1 -Safe` / xtask switch audit | воспроизводимые пресеты |

### P4 — память / следующий скачок (неделя 3+)

| Из | Что | Зачем |
|---|---|---|
| kelvaroq | memory-layer research (когда публичный) | тезис >100 MB → <8 MB/frame |
| DexNom | guest write-range tracking (BENCHMARK 2036→95 ms wait) | сузить copy-back |
| xcl (**ideas only**) | UMA windows `<4 GiB`, wave64 halves, async PSO stand-in | reimplement under GPL-3 |

## Vendor presets (целевой продукт)

```
AMD (Series X, no RT):
  PORT_CONSTANTS=1 PORT_DESCRIPTORS=1 THIN=1 HEAP_WORKER=1 LOOKUP_CACHE=1
  AMBIENT=0.6..0.8 CARD_STEPS=2 + FSR Quality optional

AMD (RayTime / experimental):
  DexNom flags: --rt --fsr-quality --local-gpu-memory --sparse-textures

NVIDIA (Series X, no RT):
  HEAP_WORKER=1 LOOKUP_CACHE=1 TEXTURE_BACK=1 AMBIENT_FALLBACK=1
  wave32 fixes from VItoriaBr; no FSR required
```

## Лицензионный барьер

- Все переносы внутри 1–7: GPL-3.0-or-later — OK при сохранении атрибуции.
- XCL GPL-2.0-only: **запрет copy-paste**. Допустимы: чтение спеки, независимая реализация, ссылки в `docs/`.
- Не класть игровые файлы / ключи / распаковщики DRM (asset-policy Marvisak/xcl).

## Критерии готовности v0

1. Один `cargo build --release` + GUI или Setup открывает тайтл пользователя.
2. A/B протокол (kelvaroq-style) в `docs/bench.md` на одной сцене AMD и одной NVIDIA.
3. World ≥12 fps median на 7900-class AMD без RT; ≥8 fps на 4070-class NVIDIA.
4. Session ≥20 min без device removal на обоих пресетах (или известный repro в issues).
5. Attribution file: что взято из какого форка/коммита.

## Следующий инженерный шаг

1. `git clone` victory-fork → `VIctory-Best/engine` (subtree или submodule).
2. Cherry-pick PORT_* из 7900XTX на отдельной ветке `feat/port-constants`.
3. Включить HEAP_WORKER/LOOKUP_CACHE в default play preset + документ A/B.
4. Параллельно скелет лаунчера из kelvaroq (или тонкая обёртка над DexNom Setup).

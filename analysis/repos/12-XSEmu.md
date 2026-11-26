# XSEmu — отчёт по репозиторию

Источник: [zortos293/XSEmu](https://github.com/zortos293/XSEmu) · HEAD свежий (pushed 2026-11-26) · ~183★ · Rust · **GPL-2.0-only**.

## Идентичность

Wine-style runner Xbox Series X|S GDK → Windows x64. Явно построен на **[XCL](https://github.com/ivall/xcl) / xcl-dev** (`UPSTREAM.md` = README XCL). Не форк VIctory.

Статус: experimental; совместимость тайтлов — заявления upstream XCL (Minecraft Preview / Unicorn Overlord playable; GTA VI — не фокус README XSEmu).

## Лицензия (критично для Best)

**GPL-2.0-only** — как `xcl` и оболочка Percy. В GPL-3 Best **код не копировать**. Идеи/docs/env — reference only.

## Что внутри (полезное как reference)

| Тема | Где | Для Best |
|---|---|---|
| RDNA2 → HLSL → DXIL + caches | `gpu/recomp`, translated/DXIL/driver blob | Сравнить с VIctory shader path; не merge |
| Wave64 на host wave32 | `docs/wave64-on-wave32.md` | Рядом с klbf `PS_HALVES` (уже в AMD Best) |
| Async PSO / bind budgets | `pso_async`, `XCL_BIND_BACKSTOP_MS`, frame stall | Сравнить с Best pipeline wait / GATE_S |
| DirectStorage + BCPack | HLE | Best уже имеет DStorage; BCPack tables — XCL/VIctory policy |
| `HANDOFF.md` (~177 KB) | research dump | Читать при XCL-gap hunt |

## Вердикт для Best

| Действие | |
|---|---|
| Clone / pin | Опционально рядом с `xcl` как зеркало |
| Surgical port | **Нет** (GPL-2) |
| Watch | XCL PR / HANDOFF ideas already covered by `analysis/repos/08-xcl.md` |

**Итог:** репак/обёртка XCL, не новый донор VIctory-линии. Не добавлять в inbound ports.

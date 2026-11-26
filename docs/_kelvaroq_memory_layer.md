# kelvaroq memory layer — Best status

Canonical 2026-11-26. Credit: fablinoo/kelvaroq (GPL-3).

| Slice | Best |
|---|---|
| Patches **0038–0048** (direct constants, rebar, queue2, mesh launch, plaincopy, …) | **In Best** (both engines where applicable; some stay opt-in) |
| **0061** `VICTORY_NO_DRAWS` | **In Best** both — `_kelvaroq_0061_port.md` (default off) |
| **0062** lazy remap / **0063** UMA + donor public “unified memory” layer | **Deferred** — donor side is still thesis/README-level, not a drop-in layer for Best’s memory model. Correctly not ported. |
| **0064** frame-log counter deltas | **NVIDIA only** (`1d2af0e`, `_kelvaroq_0064_port.md`). **Not mirrored on AMD** (bucketed `taken()` / no `framelog` sites). |
| **0055** / **0058** | **Skip** (batch sync / CLZERO model mismatch) |

xcl UMA remains GPL-2 reference-only — never copy.

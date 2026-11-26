# Progress

## Critical triage

See `docs/_critical_triage.md`.

### Landed

- AMD SHOW_AFTER heap_worker `bd60cac`
- AMD QUICK_FIND `any` key `1a2f6a4`
- NVIDIA TEXTURE_BACK default-on `dc2d10c`
- NVIDIA LOD undef (cool_fox `caec503`)
- NVIDIA victory-fork +4 → `8c02dee`
- AMD PORT_CBV / GUARD(partial) / JOURNAL(heaps) / OUTPUT → `9008098` (default-off)
- Fence wait harden + RTV/DSV fence-retire → `2eddec7` / `69b4692`
- NVIDIA fill_ahead default-wait (`VICTORY_FILL_WAIT=0` opt-out)
- descriptor `record_key` probe + residency critical caps → `b9a240f` / `79ed44a`
- `-Safe` ASYNC_SUBMIT=0 + FILL_WAIT; Residency/RT docs (Best `eb3b6f0`)
- host! soft-fail (no panic) → `65465a0` / `9a6bb28`
- Launcher quoting / script TargetDir+diag guards
- COMPAT SLOT_VIEWS corrected

Upstream notes: `docs/_upstream_pull.md` · remaining wave: `docs/_remaining_fixes.md`

### In flight

- writeback · PORT_GUARD deep · ambient sky · dead_on_edge

### Skipped / deferred

- kelvaroq README-only
- Belobug ambient donor (use VItoriaBr sky path instead)
- device removal / RAYS root cause — needs dump

## HEADs

| Engine | HEAD |
|---|---|
| `engine/` | `65465a0` _(writeback/ambient WIP)_ |
| `engine-amd/` | `9a6bb28` _(ambient/writeback WIP)_ |

## Still open

device removal/RAYS root (dump) · writeback · PORT_GUARD deep · ambient · dead_on_edge

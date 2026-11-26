# Progress

## Critical triage

See `docs/_critical_triage.md`.

### Landed

- AMD SHOW_AFTER / QUICK_FIND / PORT_CBV+JOURNAL heaps / OUTPUT
- NVIDIA fork +4, LOD undef, TEXTURE_BACK default-on
- Fence wait + RTV/DSV retire → `2eddec7` / `69b4692`
- fill_ahead default-wait; `-Safe` ASYNC_SUBMIT=0
- record_key probe + residency critical → `b9a240f` / `79ed44a`
- host! soft-fail → `65465a0` / `9a6bb28`
- Writeback gated (`VICTORY_WRITEBACK=1`) + ambient sky capture → `03e1c06` / `791af3b`
- AMD Notes 64-shard (`VICTORY_PORT_JOURNAL=1`) in `791af3b`

Details: `docs/_upstream_pull.md`, `docs/_remaining_fixes.md`

### In flight

_(none)_

### Still deferred

- AMD range Mapping (writeback uses global lock); Claims/GUARDS/GUARD_HOT
- writeback relay/stall hooks
- ambient sky raise sample; dead_on_edge (fill_phis)
- device removal / RAYS root — needs dump

## HEADs

| Engine | HEAD |
|---|---|
| `engine/` | `65465a0` |
| `engine-amd/` | `791af3b` |

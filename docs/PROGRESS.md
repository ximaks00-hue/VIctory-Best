# Progress

## Critical triage

See `docs/_critical_triage.md`. Executive: `docs/_full_audit.md`.

### Landed (latest)

- Safe-by-default play-best / launcher (`-Unsafe` for aggressive)
- build-best: diagnostics feature only on diag profile
- xmem `title_used` ← physical pages (`c06bd66` / `8ff3381`)
- Docs drift fixed (COMPATIBILITY / `_full_audit` HEADs + writeback status)
- Prior wave: fence/RTV/fill_ahead, host!/record_key, writeback gated, sky capture, Notes 64

### Still deferred / dump

- ASYNC_SUBMIT pin rewrite (scripts Safe; code still on unless `=0`)
- Device removal / RAYS — dump
- Writeback relay/stall; AMD range Mapping; Claims/GUARD_HOT
- dead_on_edge; sky raise sample; UMA ceiling
- Dual-engine fork by design; no in-game measure yet

## HEADs

| Engine | HEAD |
|---|---|
| `engine/` | `c06bd66` |
| `engine-amd/` | `8ff3381` |
| Best root | `8f27358` |

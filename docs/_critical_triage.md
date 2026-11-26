# Critical / High triage (user report 2026-11-26)

HEADs at triage start: `77d8bd6` / `5983166`. Status after this wave below.

## Critical

| Item | Status |
|---|---|
| AMD HEAP_WORKER ignores SHOW_AFTER | **Landed** `bd60cac` — show-wave + defer publish (`_amd_show_after_worker_port.md`) |
| Deferred raw pointers + ASYNC_SUBMIT UAF | **Mitigated** — engines **opt-in** (`ASYNC_SUBMIT=1` only); Best Safe default; `-Unsafe` sets `=1`; AMD THIN no longer overrides `=0`; full pin rewrite still open |
| AMD `Detached::release_tables` | **Already landed** `e0879e0` (report stale) |
| SLOT_VIEWS on both | **Docs fixed** — AMD uses VIEW_ADDRESSES; COMPATIBILITY corrected |
| Signature keep-console vs sort-by-register | **Open / by design** dual engines — document, do not unify blindly |
| TEXTURE_BACK defaults opposite | **Fixed** NVIDIA `texback.rs` unset→ON (match AMD); commit on engine |
| Best-Launcher spaces in path | **Fixed** `Escape-VictoryArg` / `Start-VictoryPowershellScript` |
| Device removal 0x887A0005 30–50m | **Open** — needs game dump / DRED playtest |
| Production writeback | **Landed** gated `VICTORY_WRITEBACK=1` (`03e1c06` / `791af3b`); relay/stall still deferred |
| amdxc64 without COMPILER_GUARD | **Mitigated** AMD default-on Belobug |
| VICTORY_RAYS device loss ~1.5m | **Open** — keep RT opt-in / off for stability |
| OOM on 32 GiB hosts | **Mitigated** — `-Residency`; critical prefetch 8 MiB, bake 384 MiB floor, REBAR half/off; dump still useful |
| xmem `title_used` = process PagefileUsage | **Fixed** — prefer physical 64 KiB pages; process commit only logged |

## High

| Item | Status |
|---|---|
| AMD QUICK_FIND missing `any` in key | **Landed** `1a2f6a4` (`_amd_quickfind_fix.md`) |
| Fence Signal/wait warn → silent desync | **Landed** `2eddec7` / `69b4692` — private-event wait after settle; SetEventOnCompletion Err → retry/fail |
| NVIDIA fill_ahead no wait | **Landed** `2eddec7` — default wait; `VICTORY_FILL_WAIT=0` opt-out; play-best sets `=1` |
| RTV/DSV ring 1024 no fence-retire | **Landed** `2eddec7` / `69b4692` — per-slot fence + wait before reuse |
| FFI raw deref / `host!` panic | **Landed** — `record_key` probe `b9a240f`/`79ed44a`; host! soft-fail `65465a0`/`9a6bb28` |
| Marvisak dead_on_edge | **Deferred** — fill_phis contract (`_remaining_fixes.md`, `_marvisak_dead_on_edge_port.md`) |
| Marvisak POPS | **Landed** AMD `5983166` |
| LOOKUP_CACHE vs QUICK_FIND | **Docs** — different names by design; AMD uses QUICK_FIND |
| Scripts both+TargetDir / silent release | **Fixed** build-best throws; play-best refuses silent diag→release |

## Already false / stale in report

- Wave32 join-guard — both
- release_tables AMD — `e0879e0`
- POPS AMD — `5983166`
- writeback_math tests NVIDIA — by design

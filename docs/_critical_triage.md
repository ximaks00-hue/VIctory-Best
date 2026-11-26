# Critical / High triage (user report 2026-11-26)

HEADs at triage start: `77d8bd6` / `5983166`. Status after this wave below.

## Critical

| Item | Status |
|---|---|
| AMD HEAP_WORKER ignores SHOW_AFTER | **Landed** `bd60cac` — show-wave + defer publish (`_amd_show_after_worker_port.md`) |
| Deferred raw pointers + ASYNC_SUBMIT UAF | **Fixed** — full pin rewrite both engines (`_async_submit_pin_port.md`); Safe still `ASYNC_SUBMIT=0`; `-Unsafe` sets `=1` |
| AMD `Detached::release_tables` | **Already landed** `e0879e0` (report stale) |
| SLOT_VIEWS on both | **Docs fixed** — AMD uses VIEW_ADDRESSES; COMPATIBILITY corrected |
| Signature keep-console vs sort-by-register | **Open / by design** dual engines — document, do not unify blindly |
| TEXTURE_BACK defaults opposite | **Fixed** NVIDIA `texback.rs` unset→ON (match AMD); commit on engine |
| Best-Launcher spaces in path | **Fixed** `Escape-VictoryArg` / `Start-VictoryPowershellScript` |
| Device removal 0x887A0005 30–50m | **Open** — needs game dump / DRED playtest |
| Production writeback | **Landed** gated `VICTORY_WRITEBACK=1` (default off); relay/card-merge/BACK_OWN_VIEW + stall landed (`_writeback_relay_stall_port.md`) |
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
| RTV publish race (`mark.swap`) | **Landed** — per-list claim window both engines (`_rtv_ring_claim_window.md`) |
| FFI raw deref / `host!` panic | **Landed** — `record_key` + hot-path `view`/`tagged_record`/`record_at` probe (`_descriptor_hotpath_probe.md`); host! soft-fail `65465a0`/`9a6bb28` |
| Marvisak dead_on_edge | **Blocked** — fill_phis / STRICT_JOINS; half-port forbidden (`_marvisak_shader_watch_backlog.md`) |
| Marvisak kill_exit | **Ported** — discards / kill_exit both trees (`_marvisak_kill_exit_port.md`) |
| Marvisak konst / watch | **Partial** — konst waits on dead_on_edge. `guard_aliases` landed (NVIDIA) / already in AMD `cover`. Pre-guard byte save and armed-page `saved`/`refreshed` blocked (`_marvisak_watch_chain_port.md`) |
| Marvisak memory_mark | **Skip** — different bitmap model (`_marvisak_memory_mark_port.md`) |
| Marvisak POPS | **Landed** AMD `5983166` |
| kelvaroq 0038–0048 / 0061 | **In Best** — `_kelvaroq_memory_layer.md` |
| kelvaroq UMA/remap 0062–0063 | **Deferred** — donor still thesis/README; correct |
| kelvaroq 0064 AMD mirror | **Not mirrored** — NVIDIA only |
| Percy/Scarlett/klbf tails | **Partial** — `_scarlett_klbf_percy_tails.md` (PAGE_LIST in Best; water/FG/FSPX out) |
| LOOKUP_CACHE vs QUICK_FIND | **Docs** — different names by design; AMD uses QUICK_FIND |
| Scripts both+TargetDir / silent release | **Fixed** build-best throws; play-best refuses silent diag→release |

## Already false / stale in report

- Wave32 join-guard — both
- release_tables AMD — `e0879e0`
- POPS AMD — `5983166`
- writeback_math tests NVIDIA — by design

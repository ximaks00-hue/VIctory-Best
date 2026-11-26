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
| VI-BR RT miss + face bake | **Landed** both — opt-in `VICTORY_RT_MISS` / `RT_SKIN` / `SKIP_RT_SHADOW`; bake names always (`_vi_br_rt_miss_bake_port.md`) |
| VI-BR card compare join | **Landed** both — `VICTORY_CARD_COMPARE_JOIN` default on; `=0` one pass each (`_vi_br_card_compare_join_port.md`). Awake / keys / icon / SHOW_AFTER / dirty-list compact still out |
| LOOKUP_CACHE vs QUICK_FIND | **Docs** — different names by design; AMD uses QUICK_FIND |
| Scripts both+TargetDir / silent release | **Fixed** build-best throws; play-best refuses silent diag→release |
| Vice-Tay ambient band / constants order | **Landed** opt-in both engines (`_vice_tay_ambient_order_port.md`). DualSense HID + NVIDIA panel landed (`_vice_tay_dualsense_panel_port.md`). 4070 profile and RTV mismatch logs deferred |
| Depth-shaded ambient resolve | **Landed** opt-in both engines, `VICTORY_AMBIENT_DEPTH=1` default off (`_depth_shaded_ambient_port.md`). Belobug `0603123`..`cd9f78c` via VItoriaBr `d0af132` and CBL `0d6022c`. Sky-dome tint and CBL upload scheduler deferred |
| RDNA `PORT_BUFFERS` line | **Landed AMD opt-in** — `VICTORY_PORT_BUFFERS=1` off in Safe/`-Port`; GDDR6 keep + in-place `place_copy`/`card_steps` (`_victory_rdna_port_buffers_port.md`). NVIDIA still deferred |
| RDNA DynamicBits + `land_many` | **Landed both** — packed dynamic free-list and parallel texture readback (`_victory_rdna_dynamicbits_land_many_port.md`). No Safe flip. BufferSweep span cache, null templates, preset defaults deferred |
| Vertex `console_ops` + `WATCH_APART` | **Landed** — `#UD` fallback both loaders; NVIDIA `VICTORY_WATCH_APART=1` default off; AMD already `Asking` (`_vertex_console_ops_watch_apart_port.md`). Launcher not ported. `console_insn` not replaced |
| vilocity histogram barrier + D16 bits | **Landed both** — `VICTORY_GROUP_SYNC_FULL` (default includes `LuminanceFromHistogram`) and `VICTORY_D16_BITS` default on (`_vilocity_histogram_d16_port.md`). `HALF_VIEWS` already on NVIDIA; AMD half-view path not added. `compat/` GPL-2 not copied |
| flamingo mesh stride + LDS + OSD | **Landed both** — stride X×Y×Z and LDS atomics as reads, always on; `VICTORY_OSD` opt-in (`_flamingo_skinning_osd_port.md`). Card-wide buffer copies (runs 237–238) not ported. Discord skipped |
| VIctory-NVIDIA mouse device | **Landed both** — GameInput kind `0x20`, on unless `VICTORY_GAMEPAD_MOUSE=0` (`_victory_nvidia_mouse_port.md`). DualSense kept. `WINDOWS_BAR_MB` already present; play-nvidia BAR auto deferred |

## Already false / stale in report

- Wave32 join-guard — both
- release_tables AMD — `e0879e0`
- POPS AMD — `5983166`
- writeback_math tests NVIDIA — by design

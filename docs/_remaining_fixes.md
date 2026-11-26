# Remaining fixes (FFI / Safe / OOM wave)

Appended 2026-11-26. Companion to `_critical_triage.md`.

## Landed this wave

| Item | Where |
|---|---|
| `host!` missing-export soft-fail | **Parent owns** `victory-hle` `files.rs` (OnceLock/`*mut` Sync fix in flight) — this wave left it alone |
| `record_key` title-handle probe via `host::read_into` (12 B); key `0` on fail | `victory-gpu` `descriptor/host.rs` both |
| `-Safe` → `VICTORY_ASYNC_SUBMIT=0` + `FILL_WAIT=1` + launcher tooltips | `scripts/play-best.ps1`, `Best-Launcher.ps1`, `COMPATIBILITY.md` |
| Residency critical: prefetch 8 MiB, bake floor 384 MiB, `rebar_limit` half/off | `residency.rs` + `shadow::rebar_for` both |
| RT / BVH remain opt-in (`-RayTracing` only) | play-best notes |

## Still open

| Item | Notes |
|---|---|
| **ASYNC_SUBMIT UAF** | Deferred CPU steps still hold title addrs as `usize` when `VICTORY_ASYNC_SUBMIT≠0`. Mitigate with `-Safe`. Full pin / `title_memory_reading_range` writeback rewrite **not** done here (DexNom plan). |
| **Device removal 0x887A0005** | Needs game dump + DRED playtest; not a code guess. |
| **VICTORY_RAYS / BVH loss ~1.5m** | Keep RT off unless investigating; capture dump when enabling `-RayTracing`. |
| **OOM 32 GiB** | `-Residency` + critical throttles help; still dump-needed if abort persists. |
| **Fence Signal/wait warn** | Owned by other agent (`host.rs` / `fence.rs`) — do not collide. |
| **fill_ahead / RTV ring** | Owned by other agent (`host.rs`) — do not collide. |
| **Production writeback** | Deferred; tests only. |

## Safe / Residency cheat-sheet

```text
.\scripts\play-best.ps1 -Exe <game.exe> -Vendor nvidia -Safe
.\scripts\play-best.ps1 -Exe <game.exe> -Vendor nvidia -Residency
.\scripts\Best-Launcher.ps1   # Safe / Residency / Ray tracing checkboxes
```

- **Safe:** stability path — forces `ASYNC_SUBMIT=0` (no deferred-addr UAF), `FILL_WAIT=1` (NVIDIA).
- **Residency:** 32 GiB hosts — `VICTORY_RESIDENCY=1`, REBAR 2048 (runtime-halved under critical commit), bake upload, levels on demand.
- **Ray tracing:** leave unchecked unless you have a dump plan.

# Marvisak shader / watch backlog

Canonical status 2026-11-26. No half-ports. Credit: Marvisak-VIctory (GPL-3).

| Item | Donor | Status | Why |
|---|---|---|---|
| `dead_on_edge` | `366a978` (#2468) | **Blocked** | Needs full `fill_phis` / `live_edges` / `never_taken` / `konst` contract. Best uses `Lower::dead` + `STRICT_JOINS`. Six-line kill alone replaces join filling — **half-port forbidden**. `_marvisak_dead_on_edge_port.md` |
| `kill_exit` | `4a53da7` (#2306) | **Ported** | `discards` + `kill_exit` + emit `discard` / `killing` retry on both trees. Loop-to-null-export stays a branch. No `dead_on_edge` / `fill_phis`. `_marvisak_kill_exit_port.md` |
| Guarded `v_mov` in `konst` | `120233c` (#2448) | **Blocked** | The ignore lives in `Lower::konst`. Best has no `konst` walk; the `v_mov_b32` arms are not a phi constant fold. Couples with `dead_on_edge`. |
| Pre-guard bytes | `384b0c0` | **Partial** | Ordering landed on NVIDIA `release` (AMD `unguard` already). No per-fault byte save: Best copy-back uses the submission snapshot. `_marvisak_watch_chain_port.md` |
| Armed-page alias / partial refresh | `136e39d` / `106377d` | **Blocked** | `Tracked::saved` / `refreshed` / `copy_back_marked` are not Best's journal + `Shadow::before`. `merge_under_writes` already updates that snapshot. |
| `guard_aliases` | `136e39d` | **Landed** | NVIDIA `guard_aliases` keeps the block not clean. AMD `cover` already did. |
| `memory_mark` straddling | `e815cef` (#2484) | **Skip** | Best flat 64 KiB directory ≠ donor two-level bitmap (`_marvisak_memory_mark_port.md`) |

## Order if unblocked

1. Do **not** start with dead_on_edge alone.
2. Watch chain is independent of shader phi. `guard_aliases` is in (NVIDIA new, AMD `cover`). Pre-guard *byte save* and armed-page `saved`/`refreshed` stay blocked on the journal model (`_marvisak_watch_chain_port.md`).
3. `kill_exit` is in. `konst` still waits on the `dead_on_edge` phi contract.

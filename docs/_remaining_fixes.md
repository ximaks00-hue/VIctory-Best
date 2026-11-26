# Remaining heavy ports — landed vs deferred

Updated after writeback / PORT_JOURNAL / ambient / dead_on_edge pass.

## HEADs (this pass)

| Tree | Commit | Note |
| --- | --- | --- |
| `engine/` (NVIDIA) | `03e1c06` writeback+sky; tip may be later (e.g. hle soft-fail) | |
| `engine-amd/` | `791af3b` | writeback slice + Notes 64 + ambient sky |

## A — Production writeback (`VICTORY_WRITEBACK=1`, default **off**)

### Landed (NVIDIA `engine/`)

- `physical_spans` / `physical_changes` + test in `inplace.rs`
- DexNom range `Mapping` in `watch.rs` (replaces process-wide `RwLock<()>`)
- Production `mod writeback`; Remapping drop → remapped when flag on
- Sync `hand_back` / `copy_back_with` Owners filter when flag on
- Relay / card-merge / `VICTORY_BACK_OWN_VIEW` Owners filter when flag on (`relay_merge`, `card_merge`, `card_merge_relay`; own-view plant skipped while the flag is on)
- `blocked_by` stalls `Refresh` / `GpuWrite` via `needs_new_snapshot` when flag on (flat `written` slice; no stall on ordinary overlap when flag off)
- Late-landing `writeback_owners` / `declare` when several flights land together
- `writeback::starting` before settle; `published` after sync hand_back and after relay/settle landings
- `writeback_math` tests kept

### Landed (AMD `engine-amd/`)

- Same `writeback` module + sync Owners wire
- Same relay / card-merge Owners wire and `blocked_by` stall hook
- `physical_*` wired from Remapping drop when flag on (diffs that remap's range only)
- DexNom range `Mapping` in `watch.rs` (Mutex + Condvar). `title_memory_reading_range` pins that range; `title_memory_remapping()` is `ALL_MEMORY`. `CHANGES` / `came_back` / `CHANGING` bags kept for title-thread faults (`docs/_amd_range_mapping_port.md`)
- **`VICTORY_LAND` beside-view path** is not used for those stores while writeback is on (sequential `relay_merge` / `card_merge_relay` so the owner filter wins)

### Deferred (both)

- None for the relay/card-merge/stall slice. Flag stays default **off**. Raise sky sample has landed (section C).

## B — AMD PORT_GUARD / PORT_JOURNAL

### Landed

- Host-side PORT_GUARD planning / JOURNAL heaps (prior HEAD ~9008098)
- **Notes([RwLock\<Shard\>; 64])** journal sharding; `VICTORY_PORT_JOURNAL=1` uses shared `note_shared` / hold path; off path notes under `journal_mut`
- Port7 frame counts wired
- **Claims / BUSY / GUARDS RwLock / VIEWS skip / `VICTORY_GUARD_HOT`** on AMD (`docs/_port_guard_claims_port.md`). Off unless `VICTORY_PORT_GUARD=1`; hot off unless set

### Deferred

- NVIDIA `engine/`: no port #6 (claims, VIEWS skip, GUARD_HOT)

## C — Ambient sky (`VICTORY_AMBIENT_SKY`)

### Landed (both engines)

- `sky_settings` / `sky_drawn` / `SKY` / `SKY_IMAGE` beside Best estimate
- Pipeline `draws_sky` + draw hooks
- Raise samples the sky (`from_around`, SRV `t1`) — `docs/_sky_raise_sample_port.md`
- **Unset defaults on** when `VICTORY_AMBIENT` is on: `[0.36, 0.05, 0.4]`. Empty or `off` disables. `gain,least,power` tunes

### Deferred

- None for this slice. RT / the ray builder stay opt-in; the stand-in is still off while `builder_runs()`

## D — Marvisak shader / watch backlog

Canonical: `docs/_marvisak_shader_watch_backlog.md`.

| Item | Status |
|---|---|
| `dead_on_edge` | **Blocked** — fill_phis / STRICT_JOINS; half-port forbidden |
| `kill_exit` | **Ported** — `_marvisak_kill_exit_port.md` |
| guarded `v_mov` in `konst` | **Blocked** — needs `Lower::konst` + `dead_on_edge` |
| watch: pre-guard byte save, armed-page `saved`/`refreshed` | **Blocked** — journal + submission snapshot (`_marvisak_watch_chain_port.md`) |
| watch: `guard_aliases` | **Landed** NVIDIA; AMD `cover` already |
| `memory_mark` | **Skip** — different bitmap model |

## Checks

- `CARGO_TARGET_DIR=C:\vt-eng` → `cargo check -p victory-gpu -p victory-shader` (NVIDIA): OK at writeback commit
- `CARGO_TARGET_DIR=C:\vt-amd` → `cargo check -p victory-gpu` (AMD): OK after range Mapping

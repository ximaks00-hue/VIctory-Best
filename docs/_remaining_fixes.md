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
- `writeback::starting` before settle; `published` after sync hand_back
- `writeback_math` tests kept

### Landed (AMD `engine-amd/`)

- Same `writeback` module + sync Owners wire
- `physical_*` wired from Remapping drop when flag on
- **Range Mapping deferred** on AMD (keeps `RwLock<()>` + `came_back` / `CHANGES`); `title_memory_reading_range` pins globally

### Deferred (both)

- Relay / card-merge / `VICTORY_BACK_OWN_VIEW` still plant full spans
- `blocked_by` / `needs_new_snapshot` stall hook (plan step 5)
- Late-landing `writeback_owners` / `declare`

## B — AMD PORT_GUARD / PORT_JOURNAL

### Landed

- Host-side PORT_GUARD planning / JOURNAL heaps (prior HEAD ~9008098)
- **Notes([RwLock\<Shard\>; 64])** journal sharding; `VICTORY_PORT_JOURNAL=1` uses shared `note_shared` / hold path; off path notes under `journal_mut`
- Port7 frame counts wired

### Deferred

- Claims / BUSY / GUARDS Mutex→RwLock / VIEWS kernel skip / `VICTORY_GUARD_HOT`
- Full shared-lock fault/protect rewrite from xtx

## C — Ambient sky (`VICTORY_AMBIENT_SKY`)

### Landed (both engines)

- `sky_settings` / `sky_drawn` / `SKY` / `SKY_IMAGE` beside Best estimate
- Pipeline `draws_sky` + draw hooks
- **Default off** (`unset` / `off`) until raise samples the sky; set `gain,least,power` to enable capture
- `sky_for_raise()` ready; raise shader sample **deferred**

## D — dead_on_edge

### Deferred (both)

Blocked by fill_phis / `live_edges` / `never_taken` / `konst` contract (see `docs/_marvisak_dead_on_edge_port.md`). Six-line kill alone would replace Best join filling / STRICT_JOINS. No half-port.

## Checks

- `CARGO_TARGET_DIR=C:\vt-eng` → `cargo check -p victory-gpu -p victory-shader` (NVIDIA): OK at writeback commit
- `CARGO_TARGET_DIR=C:\vt-amd` → same for AMD: OK after Notes + writeback

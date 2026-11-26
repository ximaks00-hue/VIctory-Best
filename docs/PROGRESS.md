# Progress (engineering log)

**Product status (canonical):** [`STATUS.md`](STATUS.md) · **Model:** [`ARCHITECTURE.md`](ARCHITECTURE.md)

## Product shell (this wave)

- `docs/ARCHITECTURE.md` — core + dual backends, GAME_DIR, modes
- `docs/STATUS.md` — readiness table
- `scripts/GameDir.ps1` — GameDir contract / LinkExe
- `scripts/Play.ps1` — single product entry (Safe + Residency + Series X)
- `play-best.ps1` — `--console`, `VICTORY_GAME_DIR` / cache-best defaults
- README rewritten as product face

## Backend HEADs

| Tree | HEAD |
|---|---|
| `engine/` | `dcc650d` |
| `engine-amd/` | `5f9a2c3` |
| Best root | `b420491`+ |

## Session notes (2026-11-26)

- Card `no_room` retry (Wave B #11, upstream #3198) into both `victory-gpu` trees: `E_OUTOFMEMORY` waits `NO_ROOM_AGAIN_MS` and is asked again; other failures stay refused — `docs/_card_no_room_retry_port.md`.
- NVIDIA sampler phi dual (Wave B #12) into `engine/` `emit/lower.rs` only: a phi of immediate samplers picks a static slot or branches the sample (`call_sample`). Cube LOD/`_cl` and mesh `0x1FF` unchanged. AMD already had it and was not edited — `docs/_sampler_phi_dual_port.md`.
- NVIDIA translator catch-up (Wave B #7–#10) into `engine/` only: mesh corner mask `0x1FF`, cube gradient LOD is DXIL log2 plus `_cl` minimum, shader-cache staging retries a new name (AMD `0aa61ef`, not fork truncate), pipeline `make` finishes the queue entry if the build panics — `docs/_nvidia_translator_catchup_port.md`. Safe defaults unchanged. #11 card `no_room` landed later the same day in both engines. AMD not edited for #1353 (Rust panic catch still absent there).
- AMD port #6 GUARD tail: Claims / BUSY, `GUARDS` RwLock, `VIEWS` kernel skip, `VICTORY_GUARD_HOT` — `docs/_port_guard_claims_port.md`. Still off unless `VICTORY_PORT_GUARD=1`. NVIDIA `engine/` not ported.
- Ported cool_fox @ `776b73e` correctness into both `victory-gpu` trees: blendshape `required_initialization`, sparse mip + `TextureReady`, shared `table_extents` — `_cool_fox_init_sparse_port.md`. Skipped PORT Claims / GUARD_HOT / ambient default-on / SLOT_VIEW_ADDRESSES.
- Ported `VICTORY_PS_QUAD_READS` (default ON) into both `victory-shader` `lower.rs` trees from victory-amd — see `_victory_amd_ps_quad_port.md`.
- Ported write-watch s2 opt-in knobs (`HOLES_KEEP` / `OPEN_RUNS` / `VIEW_RECHECK` / `JOURNAL_FREE`) into both `victory-gpu` `watch.rs` trees — see `_victory_amd_watch_s2_port.md`.
- Ported opt-in `VICTORY_SYNC_SKIP=1` into both `victory-gpu` descriptor heaps — see `_victory_amd_sync_skip_port.md`.
- ASYNC_SUBMIT **full pin rewrite** both engines — Fill owns bytes, early Refresh when behind, Detached `title_memory_reading` pins — `_async_submit_pin_port.md`. Safe still `ASYNC_SUBMIT=0`.
- Ported opt-in **`VICTORY_CLAMP_BATCH`** (Neptune) into NVIDIA `draw.rs` only; AMD skipped (`INDIRECT_BATCH`) — `_neptune_clamp_batch_port.md`.
- Ported opt-in **`VICTORY_PAGE_LIST`** (klbf-lab) into both `dstorage.rs` trees; default remains Submit — `_klbf_page_list_port.md`.
- Ported victory-fork correctness trio **#1320** (`submit_split` → `tables_done`), **#1336** (alias `Held` pin), **#1324** (dynamic heap `NEXT_ID`) into both engines — `_victory_fork_correctness_port.md`.
- Descriptor hot-path probe: `view` / `view_and_key` / `tagged_record` / `record_at` use `read_into` (same as `record_key`) — `_descriptor_hotpath_probe.md`.
- RTV/DSV claim-window mirrored into AMD Best (`publish_view_ring(value, lists)` + list/loose slots) — `_rtv_ring_claim_window.md`.

## Next toward “correct product complete”

1. First measured Play on user dump → fill STATUS “in-game A/B”
2. Product A/B whether Safe can enable ASYNC after pin (still off by default)
3. Monorepo GPU split only after Play loop exists (non-blocking)

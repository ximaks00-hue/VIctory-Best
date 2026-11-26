# victory-fork correctness trio → VIctory-Best

**Date:** 2026-11-26  
**Donor:** `d:\GTA 6 inD3X\victory-fork` @ `52ac4ec` (GPL-3.0-or-later)  
**Targets:** both `engine/` and `engine-amd/` `crates/victory-gpu`  
**Policy:** surgical port; do not break ASYNC pin / HEAP_FAST / SYNC_SKIP already in Best.

## Landed

| PR | Title | Engines | Files |
|---|---|---|---|
| #1320 (`af23c65`) | `submit_split` → `tables_done` after `host.execute` | both | `queue.rs` |
| #1336 (`a463dcb`) | Pin alias source as `Held` under `TARGETS_AT` | both | `resource.rs`, `draw.rs` (+ AMD `external.rs`) |
| #1324 (`52ac4ec`) | Dynamic heap identity (`NEXT_ID` / `HostHeap::id`) | both | `descriptor/host.rs`, `descriptor.rs`, `draw.rs` |

## Notes

- #1320 mirrors the existing `submit_cut` call: lists that run at once on the non-detach path leak dynamic table slots until title reset when `VICTORY_CUT_WAITS=0`.
- #1336: `alias_of` → `Option<Held>`; `Held::get`; `add_ref_alive` under the lock; draw/external use `source.get()`. AMD `ahead.rs` / placed-hold path keep `.is_some()` / `.is_none()` (temporary pin is fine).
- #1324: `State.dynamic` is `(heap, id, first, n)`; `release_dynamic(heap, id, first, n)` / `HostHeap::release(id, …)` no-op when identity mismatches. Best-specific HEAP_FAST / SYNC_SKIP / ASYNC fields left intact; only added `id` + `NEXT_ID`.
- Tests ported where small: held-alias source (NVIDIA + AMD, diagnostics); heap-identity release (both).

## Verify

```text
cargo check -p victory-gpu   # engine/
cargo check -p victory-gpu   # engine-amd/
```

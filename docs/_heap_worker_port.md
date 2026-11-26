# VICTORY_HEAP_WORKER port (engine-amd)

Surgical port from victory-fork `d4a528b` onto `engine-amd` branch `feat/heap-worker`. Off unless `VICTORY_HEAP_WORKER=1` and `VICTORY_LATE_WAIT` (`host::late`).

## Files

- `crates/victory-gpu/src/heap_worker.rs` — copied from the fork
- `crates/victory-gpu/src/lib.rs` — `mod heap_worker`
- `crates/victory-gpu/src/draw.rs` — `Into::{List, Ahead}`; `heap_textures` records through that; `kick` / `urgent` at the heap and early/bake call sites. AMD budget, residency, spread, and show-after behavior on the title's list is unchanged
- `crates/victory-gpu/src/host.rs` — ready lists run ahead of the title's in `execute_parts` (join points shift with them); frame line logs `heap_worker::STATS`; `HostList::refresh_textures_ahead`
- `crates/victory-gpu/src/list.rs` — `fresh_list` is `pub(crate)`; `Detached::ours`
- `crates/victory-gpu/src/descriptor.rs` — `view_and_key`
- `crates/victory-gpu/src/descriptor/host.rs` — `HostHeap::publish` (does not requeue the slot)
- `crates/victory-gpu/src/resource.rs` — `hold` for a title texture
- `crates/victory-gpu/src/object.rs` — `add_ref_alive`
- `crates/victory-gpu/src/texture.rs` — `Staging::refresh_ahead` (AMD staging; kernel read, whole or not)

`cargo` / `rustc` were not on PATH, so this was not typechecked.

# AMD range Mapping port

Donor: `engine/crates/victory-gpu/src/watch.rs` DexNom `Mapping` (Mutex + Condvar, per-range readers, one writer). Target: `engine-amd/crates/victory-gpu/src/watch.rs`.

`RwLock<()>` is gone. `title_memory_remapping()` is `title_memory_remapping_range(0..usize::MAX)`. `title_memory_reading_range` pins that range. Remapping drop diffs `physical_spans` for its range when `VICTORY_WRITEBACK=1`.

AMD fault waits stay. On take, after overlapping readers drop: `install()`, MET log, `CHANGES.fetch_add(1)`, `CHANGING.set((true, false))`. On drop: clear `guards().changing` when `CHANGING` said so, `CHANGES.fetch_add(1)`, then clear `Mapping.changing` and `notify_all`. `came_back` / `again_after_change` / `change_over` / `change_done` / `readable_view` are unchanged. No NVIDIA `framelog` on this path (AMD has none).

Call sites of `title_memory_remapping` / `title_memory_reading` keep the same signatures (`ALL_MEMORY`).

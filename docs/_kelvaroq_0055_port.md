# Kelvaroq 0055 descriptor incremental mirror (NVIDIA engine)

**Skipped.** No commit. Worktree `d:\GTA 6 inD3X\vt-k55-eng` was not created. Branch `feat/kelvaroq-0055-descriptors` was not created.

Donor: fablinoo/kelvaroq patch `0055-descriptors` (`kelvaroq/native/patches/0055-descriptors.patch`), GPL-3.0-or-later. Credit: kelvaroq. Checked against `d:\GTA 6 inD3X\VIctory-Best\engine` `main` `de415f5` (*shader: decode f16 inline constants in v_add_f16 wave sim*). No `cargo check` was run. There is no gated walk to compile.

## What the donor changes

The patch edits three files: `descriptor.rs`, `descriptor/host.rs`, and `draw.rs`.

`incremental_mirror` is `VICTORY_DESCRIPTOR_INCREMENTAL=1` only (default off). It is not the same switch as the donor’s existing `VICTORY_DESCRIPTOR_SYNC_BATCH`. When it is on, `sync_heaps_with_mode` does three things the default page walk does not:

- It keeps an `unread` set of page addresses on each placed shader-visible heap. Write-watch has already acknowledged the page; a kernel read that loses the race with an unmap is retried at the next submission.
- It does not read the whole dirty page. `snapshot_runs` splits the dirty byte range into at most three identity runs (the first twelve bytes of each descriptor). A slot whose identity straddles the page edge is read alone, so an inaccessible neighbour cannot hide the rest of the page.
- `HostHeap::mirror_snapshot` reads those twelve-byte runs through `read_into`, compares them to `MirrorState.observed`, and applies a change from the snapshot key. A run that comes back short is the page stored in `unread`. Every 64 host writes it drops the slots lock and re-reads if `revision` moved. An unchanged deferred inline constant keeps its existing null CBV (`DEFERRED_CONSTANTS`). Texture index work runs only when `texture_notes` says the slot was or is a texture.

The same patch, behind other default-off switches, also changes the draw path: `VICTORY_DESCRIPTOR_TABLE_KEYS` (`compact_tables`, `VIEW_RELEASES`, `view_from_key`, `clear_released`, `TableRecords`) and `VICTORY_DESCRIPTOR_BUFFER_SPANS` (`BufferPass`, `buffer_work`, rotating `audit_buffers`). Those are not the unread-page retry. They are a second subsystem that `mirror_snapshot` and `note_buffer` were edited to serve.

The portable test in the patch is `incremental_reads_cover_only_identities_that_touch_the_dirty_range` (`snapshot_runs` only). The unread-page test calls `sync_heaps_with_mode(false, true)`, `VirtualProtect` of `PAGE_NOACCESS`, `host.mirror_snapshot`, and `heap.unread`.

## What Best has instead

`incremental_mirror`, `sync_heaps_with_mode`, `snapshot_runs`, `mirror_snapshot`, `MirrorState`, and `VICTORY_DESCRIPTOR_SYNC_BATCH` are absent. `VICTORY_DESCRIPTOR_SYNC_BATCH` is not a separate switch already present on this tree. The gap note that treated it as one was wrong for `de415f5`.

Heap sync is `descriptor.rs` `sync_heaps` (`VICTORY_HEAP_SYNC`, default on unless `=0`), with:

- `VICTORY_HEAP_SYNC_CUT` (default off, plus `alt`) so the write-watch ask stops at the host heap’s title slots.
- `VICTORY_HEAP_SYNC_PAGE` (default on unless `=0`) so one changed page is handed to `HostHeap::mirror_copied_page` under one fingerprint lock. `=0` falls back to `mirror_copied` per slot.
- `SYNC_PARTS` timing for the ask, the kernel read, the walk, and the host writes.

A failed `read_into` does not remember the page. `written.take` has already consumed the write-watch notification, and the loop advances to the next page. That is the race the donor’s `unread` set closes, and on this tree it is closed only by the next real write.

Identity is not a twelve-byte key in an `observed` vector. `mirror_copied` / `mirror_copied_page` fingerprint the whole 16- or 32-byte record (`record_print` into `copied`). A record whose print changed is then made by `HostHeap::mirror`, which reads the live title slot again (`[tag, index, generation]` at `handle`) under `made` and `made_now`. That function also carries `heap_locks`, `keep_views`, `show_after`, `waiting_texture`, and `note_buffer(index, view, seen)`. `record_key` reads live title memory. There is no `apply_record` that consumes a snapshot key.

## Why a slice would be a half-break

The unread set is not a standalone fix in the donor. The patch inserts a failed page only inside `if incremental`, and only when `mirror_snapshot` reports a short identity run (`seen < run.end - run.start`). The default full-page walk is unchanged. Turning the same set on around Best’s `read_into` of a whole page would retry a different read, on the default path, with no `snapshot_runs` split. Leaving it default-off but still calling `mirror` after a short read reintroduces the fault the kernel snapshot exists to avoid: `mirror` reads the title slot in place.

Teaching `mirror` to trust a pre-read key means forking that function. The donor’s `apply_record` does not have Best’s `made_now` fast path, show-after holds, or kept placed-texture views. A second observed-key store next to `copied` would be two answers for “what this slot last was.” Skipping `mirror` for an unchanged twelve-byte identity would also ignore bytes past the identity that `record_print` currently treats as a change.

`mirror_snapshot`’s deferred-constant and `texture_notes` shortcuts need the `note_buffer` signature change and the `draw.rs` buffer-span / table-key work. Porting the snapshot without them drops the behaviour the donor measured (about 200,000 records inspected for 9,000 changes, and null CBVs left in place). Porting them is a draw-path rewrite, not a gate beside `VICTORY_HEAP_SYNC_PAGE`.

`snapshot_runs` itself would compile as a pure function, and its five assertions do not need a device. Landing that test with no caller does not implement the retry, and the unread-page test cannot be moved: it depends on `sync_heaps_with_mode` and `mirror_snapshot`.

No files under `engine` were edited.

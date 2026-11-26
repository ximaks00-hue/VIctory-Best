# Marvisak memory-mark index — both engines

**Skipped.** No commits. Worktrees `vt-mmark-eng` and `vt-mmark-amd` were not created.

Donor: Marvisak-VIctory `e815cef` (*shader: look up last byte for straddling memory writes*, #2484), GPL-3.0-or-later. Credit: Marvisak-VIctory (`d:\GTA 6 inD3X\Marvisak-VIctory`), `crates/victory-shader/src/emit/lower.rs` and `emit/memory_tests.rs`.

Checked against NVIDIA `engine` `main` `de415f5` and AMD `engine-amd` `main` `ee8e49f`. Neither tree already contains the fix. Both `emit/lower.rs` files are too far from the donor for a safe slice.

## What the donor changes

`Lower::memory` marks a dirty-bitmap bit for a write. Before `e815cef`, the bit for the last byte was `e.entry + ((end >> 16) - (lo >> 16))`, with `end = lo + (bytes - 1)` as a 32-bit add.

- A write that straddles 4 GiB wraps that add, and the bitmap UAV is updated about 512 MiB out of range.
- A write that crosses a 256 MiB region overflows the 12-bit page field into the wrong level-2 block.

The fix adds `bytes - 1` with a 64-bit add, and only when the write is more than one byte, did not miss, and crosses a 64 KiB page, looks the last byte up again through `memory_page` and marks `memory_mark_index(entry, block, l1)`. The data access stays one lookup (the first byte). The new test `straddling_writes_across_256mib_and_4gib_boundaries_mark_exact_pages` builds a 513-block two-level table and checks those bitmap bits.

That path needs `memory_dirty`, `memory_page`, `memory_mark_index`, `mark_memory_bit`, `add64`, and a level-1 / level-2 table (4096 entries per 256 MiB block, 12-bit page inside the block).

## What Best has instead

Both trees name the lookup `Lower::memory`, and neither has `memory_mark_index`.

| | Marvisak after `e815cef` | NVIDIA `lower.rs` ~2883 | AMD `lower.rs` ~3617 |
| --- | --- | --- | --- |
| Table | Two-level, `t0` in `MEMORY_SPACE` | Flat directory `t254`, `MEMORY_PAGES` = 2^21 (addresses below 128 GiB) | Same flat directory |
| Page index | `(block << 12) \| (lo >> 16 & 0xFFF)` | `((hi & 0xFF) << 16) \| (lo >> 16)`, then `umin` with `MEMORY_PAGES - 1` | Same, then `MEMORY_READ_ONLY` on the copy number |
| Mark | One bit per written page, or the level-1 index on a miss, in a dirty-bitmap UAV | One fault dword: the page number, when the copy is 0, into `u253` (`SLOT_FAULTS`) | Same fault log, stored only on the miss path; `store` can force the null view |
| Last byte | Second bitmap update via a fresh page-table lookup | No second index. Byte is `start + (lo & 0xFFFF)` of the first page's copy | Same single byte |

A search of both engines finds no `memory_dirty`, no dirty-bitmap UAV, and no `memory_tests.rs`. The only `straddles` sites in these files are 16-bit buffer elements that cross a dword, not 64 KiB pages.

Best never adds a page delta onto a level-2 entry, so the 32-bit wrap and the 12-bit overflow are not present to patch. Grafting the donor's second lookup would invent a bitmap and a two-level table the host does not bind, and it would change the fault log (one page number of a miss) into something the rest of the shader does not read. AMD also threads `store`, `MEMORY_READ_ONLY`, and `page_there` through the same function, so a splice of the NVIDIA body would drop those.

The donor test's expected bits (`4096`, `2 * 4096 + 0xFFF`, level-1 index `0x11`, block 512) describe Marvisak's table. They are not bits in Best's fault buffer.

No `cargo test` was run. There is no lowered lookup to compile.

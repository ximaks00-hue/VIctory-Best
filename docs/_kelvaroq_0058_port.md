# Kelvaroq 0058 counted CLZERO — skipped

**Skipped.** No worktrees, no branches, no commits. `vt-k58-eng` and `vt-k58-amd` were not created. `cargo test -p victory-loader --lib` was not run.

Donor: kelvaroq patch `native/patches/0058-insn-clean.patch` (`d:\GTA 6 inD3X\kelvaroq`), GPL-3.0-or-later, same terms as both trees. Credit: **kelvaroq**. The patch replaces `console_insn.rs` / `console_insn_decode.rs` with `console_cpu` (`console_cpu.rs`, `counted.rs`, `decode.rs`, `memory.rs`, `tests.rs`) and rewires `crash.rs` so one illegal-instruction handler emulates the console opcodes. Counted CLZERO (`counted::recognize` / `bulk_zero`) proves the trip count and zeroes the span in one exception, so a host without `CLZERO` does not fault each line.

Checked against NVIDIA `engine` `main` `de415f5586afd710e777ef16dc705fed24ced5ea` (`de415f5`) and AMD `engine-amd` `main` `a856d9638e08295e350f035da20b13ee416e3b3b` (`a856d96`). Neither tree has `console_cpu`. Both already batch the compiler loops the donor is replacing, and both loaders have moved past the file the patch deletes.

## Why the drop-in does not apply

The patch’s deleted `console_insn.rs` is the short emulator (one `ClzeroLoop`: `clzero; add rax, 0x40; cmp rax, reg; jb -12`). Best’s copies are not that file.

| | kelvaroq `0058` | NVIDIA `engine` `de415f5` | AMD `engine-amd` `a856d96` |
| --- | --- | --- | --- |
| Loader | New `console_cpu` module; old `console_insn` deleted | `console_insn.rs` + `console_insn_decode.rs` (no `console_cpu`) | Same names, different bytes. Also `jump` / `near` / `STUBS_LEN` used by `write_sites.rs` and `descriptor_sites.rs` |
| 12-byte `clzero; add rax,64; cmp; jb` | `counted::recognize` (also LEA, imm32/imm8, reversed CMP, signed conditions, 32-bit address size) | `ConsoleOnly::ClzeroLoop` zeroes the span in one exception | Same variant, then `patch_clzero` rewrites it to plain stores (`VICTORY_PATCH_CLZERO`, default on) |
| 15-byte `mov rax, ptr; add ptr, 64; clzero; cmp ptr, end; jb` | Not recognized. One `CLZERO`, then the title’s own `cmp`/`jb`, so the next line faults again | `ConsoleOnly::ClzeroStep` + `clzero_loop15` (`VICTORY_CLZERO_LOOP15`, default on). Title sites cited at `+0x4e8ab4c` | Not in the decoder. `crash.rs` `clzero` knows this shape, but `console_insn::emulate` already returns continue for a plain `CLZERO`, so that arm does not run |
| Flags after a bulk clear | `counted::flags` writes CF/PF/AF/ZF/SF/OF (`STATUS` `0x8d5`) and resumes inside the loop if protection changes mid-copy | 12-byte path sets `Rax` to the bound and leaves flags alone. 15-byte path leaves the title’s `cmp`/`jb` to run | 12-byte path advances `Rax` by the lines written. `crash.rs` `clzero` does set `cmp_flags`, on the arm the loader usually skips |
| Other console ops the patch folds in | RDPRU via `_rdtsc`, RDPID via RDTSCP/`GetCurrentProcessorNumberEx`, EXTRQ/INSERTQ keep the high XMM quadword, CLWB counted in `advance_writebacks`, memory via `NtReadVirtualMemory` / `NtWriteVirtualMemory` | RDPRU via `QueryPerformanceCounter`, RDPID via `GetCurrentProcessorNumber`, EXTRQ/INSERTQ zero the high quadword (Zen 5), CLWB patched to NOP, plus mwait wait timing | Same family, plus wait and CLWB site patches. `crash.rs` still has its own CLWB loop, SSE4a, and single-line `clzero` |
| `crash.rs` handler | `emulate_amd_only` becomes `console_cpu::emulate`. The `console_insn` call is removed | `console_insn::emulate` first; `emulate_amd_only` (inline `clzero` / CLWB loop / SSE4a) only if that returns 0 | Same order. `emulate_amd_only`’s `clzero` is the counted-loop copy |

`console_insn.rs`, `console_insn_decode.rs`, `crash.rs`, and `lib.rs` differ between the two engines (SHA-256 mismatch on each). AMD is not an identical mirror, so no AMD worktree.

Replacing NVIDIA `console_insn` with `console_cpu` would drop `ClzeroStep`. The title’s 15-byte clears (896 to 7,040 bytes) would fault once per line again, which is the failure `0058` exists to stop. Grafting only `counted.rs` onto the current match would race the 12-byte and 15-byte arms and the second handler in `crash.rs`, and it would not compile against AMD’s `jump` users.

## Already present

Hosts without `CLZERO` do not take one exception per line for the loops Best already names:

- NVIDIA: `ClzeroLoop` and `ClzeroStep` in `crates/victory-loader/src/console_insn.rs`, with `the_15_byte_loop_ends_where_the_processor_would_end_it`.
- AMD: `ClzeroLoop` plus `patch_clzero` in the same crate, and a second counted `clzero` in `crash.rs` for both compiler shapes.

The donor’s extra shapes (LEA stride, immediate bounds, reversed operands, signed branches, address-size `CLZERO`) are not in either tree. They are not a safe slice on top of the handlers above.

No `cargo test` was run. There is no new loader code to compile.

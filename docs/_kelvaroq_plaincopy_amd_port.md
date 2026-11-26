# kelvaroq plaincopy port (AMD engine)

Landed 2026-11-26 without game files. Source: NVIDIA `engine` `plaincopy.rs` (fablinoo/kelvaroq `0044-copy-plain`, short-page hint from `0045-watch-reservation`, GPL-3.0-or-later). The AMD fault path is that module, not the kelvaroq SEH rewrite (`victory_plain_copy` / `read(..., kernel)`).

Worktree: `d:\GTA 6 inD3X\vt-amd-plaincopy`, branch `feat/kelvaroq-plaincopy-amd`, from `engine-amd` `main` `ef8193a` (`gpu: launch one mesh record from an amplification stage`).

## Landed

`805f1a4` — `gpu: copy host reads in place when VICTORY_COPY_PLAIN=1`

- `crates/victory-gpu/src/plaincopy.rs` — NVIDIA module, including the six x64 unit tests. `copy_short` / `least` stay in the file for the NVIDIA fill caller; nothing on this tree calls them (`#[allow(dead_code)]`).
- `crates/victory-gpu/src/lib.rs` — `mod plaincopy`.
- `crates/victory-gpu/src/host.rs` — host destinations in `copy_mapped` and `read_into` try `plaincopy::copy`, then the existing read (`safecopy` when that is on, otherwise `ReadProcessMemory`). A failed or skipped short read calls `note_kernel`, so a repeat of that page can try the instruction even when the fallback was `safecopy`. Title destinations stay on the old path (`watch::again_after_change` included). The frame line calls `plaincopy::line` only while the flag is on.

## Flags

`VICTORY_COPY_PLAIN` stays **off** unless `=1`. Unset does not install the vectored handler and does not change `safecopy`.

`VICTORY_COPY_SMALL` defaults **on**, same as NVIDIA, and only matters once plain copy is on. `=0` keeps every read under 256 bytes on the fallback, including a repeat of a page just read. Unset, a cold short read still uses the fallback; a repeat of that 4 KiB page tries the copy in place. The hint stores a page number, not bytes.

## Not ported

- kelvaroq's replacement assembly (`victory_plain_copy`, frame handler, `BTreeMap` cooling) and `plaincopy::read(src, dst, len, kernel)`.
- `VICTORY_FILLS_PLAIN` / `copy_fill`. AMD fills already go through `copy_mapped`.
- `0045` watch reservation (already on this tree as `ask_watch_reservations`).
- Any game run.

## Compile

`CARGO_TARGET_DIR=C:\vt-amd`, from the worktree:

- `cargo check -p victory-gpu` — finished (`dev`)
- `cargo test -p victory-gpu --lib plaincopy` — 6 passed, 0 failed

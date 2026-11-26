# Kelvaroq 0039 rebar copies (NVIDIA engine)

Surgical port of fablinoo/kelvaroq patch `0039-rebar-copies` onto `engine` branch `feat/kelvaroq-rebar`. GPL-3.0-or-later, same terms as both trees. No game files. `engine-amd` was not edited.

Worktree: `d:\GTA 6 inD3X\vt-rebar-eng`, branched from `main` `17017cd` (`shader/gpu: pass integer d16 bits through table strides`). Gap audit rank 5.

## Landed

- `71b652d` — `gpu: opt-in read-only copies in a GPU upload heap (kelvaroq 0039)`
- `crates/victory-gpu/src/host.rs`: `Host::rebar_copy`, `REBAR_COPY_BYTES`, `release_rebar_copy`, `rebar_copy_fits`. A read-only host copy is one buffer in a GPU upload heap (`Host::gpu_upload_buffer`, the existing Resizable BAR path). The byte count stays until the resource's last release. A copy is made only while it fits under the asked limit, with a tenth of the local budget and the room already kept for big card copies and render targets still free.
- `crates/victory-gpu/src/shadow.rs`: `rebar_copies()`, `rebar_for`, `REBAR_READS`, `Shadow::rebar`. Read-only title buffers (created without unordered access) and windows outside buffers take that heap when the budget allows. A later shader write still copies back; the first and each power-of-two declaration warns that the snapshot reads write-combined memory.
- `crates/victory-gpu/src/resource.rs`: buffer registration records that unordered-access flag. Writable buffers stay on the shared or two-sided card copy.

`VICTORY_WINDOW_UPLOAD` and `VICTORY_CARD_WINDOWS_MB` are unchanged. When both that switch and rebar are on, rebar is tried first; a window it turns down can still take the older upload path. `VICTORY_CARD_BUFFERS_MIN_KB` was left as this tree already has it (optional floor, default still 1 MiB). The patch's 64 KiB card-buffer default was not taken.

## Flag

`VICTORY_REBAR_COPIES_MB` must be set to a positive number of megabytes (capped at 12,288). Unset, `0`, or a value that does not parse keeps today's placement. Kelvaroq's own patch defaults to 2,048 MB and is on unless the variable is `0`. This port stays off until a game compares the two; the flip is `Err(_) => 0` to `unwrap_or(2048)` in `rebar_copies()`.

## Compile

`CARGO_TARGET_DIR=C:\vt-eng`, from the worktree:

- `cargo check -p victory-gpu --offline` — finished, no warnings
- `cargo test -p victory-gpu --lib rebar_copy_fits --offline` — the budget predicate passed. The GPU test `rebar_copy_bytes_reach_the_card_and_the_charge_goes_with_the_buffer` is `#[ignore = "requires a GPU with upload heaps"]` and was only type-checked (`cargo test -p victory-gpu --lib rebar_copy -- --ignored` when a card with upload heaps is free).

No game run.

## AMD (not ported)

`engine-amd` has no `rebar_copy`. Its `host.rs` is split, and windows are not the NVIDIA `loose` path. A later port should call the same budget rule from whatever creates a read-only host copy there, still behind `VICTORY_REBAR_COPIES_MB`, and should not change the wide hash.

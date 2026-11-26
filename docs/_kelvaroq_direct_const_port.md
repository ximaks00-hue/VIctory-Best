# Kelvaroq 0038 direct constants (NVIDIA engine)

Surgical port of fablinoo/kelvaroq patch `0038-direct-constants` onto `engine` branch `feat/kelvaroq-direct-constants`. GPL-3.0-or-later, same terms as both trees. No game files. `engine-amd` was not edited.

Worktree: `d:\GTA 6 inD3X\vt-const-engine`, branched from current `main` `9a8cfee` (`gpu: default VICTORY_ASYNC_PRESENT on unless =0`). That `main` already contains watch reservation `19de3f5` and the null-fence wait `27ac220`. The other engine checkouts were left as they were.

## Landed

- `05d7b76` — `gpu: bind aligned constant views on the host copy (kelvaroq 0038)`
  - `crates/victory-gpu/src/draw.rs`: `CONSTANT_VIEWS`, `direct_constants()`, `direct_constant()`. A `View::Constant` in a dynamic descriptor table binds `HostHeap::constant_at` on the host copy (`shadow::find` / `Shadow::gpu` / `Shadow::refresh`) when `VICTORY_DIRECT_CONSTANTS=1`, the GPU address is a multiple of 256, the size is 1..=65536, and the 256-byte-rounded range fits in the copy. Otherwise the existing upload fill stays.
  - `crates/victory-gpu/src/host.rs`: frame line counts direct views against fills.
- `7a8681c` — `gpu: wait fill-ahead per 64 KiB piece (kelvaroq 0038)`
  - `mod fill_ahead` in `host.rs`: the global `WAIT` switch is a set of 64 KiB pieces (`WAITING` / `ANY_WAITING`). `blocked_by` calls `ahead(src, len)` instead of `on()`. `VICTORY_FILL_WAIT=1` still waits every fill.

`SLOT_VIEWS` is unchanged. It stays a root SRV (`draw.rs` heap-views bind, `pipeline/host.rs`). Constant views are not written into that table.

## Flag

`VICTORY_DIRECT_CONSTANTS=1` turns the direct path on. Unset, or any other value, keeps today's fill. Kelvaroq's own patch is on unless `=0`. This port stays off until a game compares the two; the flip is `is_some_and(|v| v == "1")` to `is_none_or(|v| v != "0")` in `direct_constants()`, plus the frame-line wording.

Piecewise fill waits have no separate switch. They are the second commit so they can be reverted on their own if constant pictures disagree. `VICTORY_FILL_WAIT=1` is the full-wait escape.

## Compile

`CARGO_TARGET_DIR=C:\vt-eng`, from the worktree:

- `cargo check -p victory-gpu` after the direct-constant commit — finished
- `cargo check -p victory-gpu` after the piecewise `fill_ahead` commit — finished

No game run.

## AMD (not ported)

`engine-amd` still fills table constants (`draw.rs` `View::Constant` → `scratch_held` + `defer_constants` + `constant_at(index, &buffer, gpu, size)`). There is no `fill_ahead` module. `VICTORY_PORT_CONSTANTS=1` (`port.rs`, default off) already places a constant ring in a host heap, so a later `direct_constant` must skip addresses that port owns or it will bind the same range twice and skip a fill the ring already replaced. Port the draw branch by hand (extra buffer argument). Take piecewise waits from this `engine` `fill_ahead`, or skip that half.

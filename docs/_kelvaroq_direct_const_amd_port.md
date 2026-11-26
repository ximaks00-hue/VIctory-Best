# Kelvaroq 0038 direct constants (AMD engine)

Surgical port of fablinoo/kelvaroq patch `0038-direct-constants` onto `engine-amd` branch `feat/kelvaroq-direct-constants-amd`. GPL-3.0-or-later, same terms as both trees. No game files. The NVIDIA `engine` tree was not edited.

Worktree: `d:\GTA 6 inD3X\vt-amd-direct-const`, branched from `engine-amd` `main` `409775f` (`gpu: default VICTORY_INDIRECT_REST off unless =1`).

Source of the bind: NVIDIA `engine` `05d7b76` (`gpu: bind aligned constant views on the host copy (kelvaroq 0038)`). The piecewise wait half is NVIDIA `7a8681c`. It is not in this commit.

## Landed

- `3b66239` — `gpu: bind aligned constant views on the host copy (kelvaroq 0038)`
  - `draw.rs`: `CONSTANT_VIEWS`, `direct_constants()`, `direct_constant()`. A `View::Constant` in a dynamic descriptor table binds `HostHeap::constant_at(index, &buffer, gpu, size)` on the host copy (`shadow::find` / `Shadow::gpu` / `Shadow::refresh` / `Shadow::buffer`) when `VICTORY_DIRECT_CONSTANTS=1`, the GPU address is a multiple of 256, the size is 1..=65536, and the 256-byte-rounded range fits in the copy. Otherwise the existing `scratch_held` + `defer_constants` fill stays. The slot still holds the buffer; that argument is the AMD difference from the NVIDIA `constant_at(index, gpu, size)`.
  - `host.rs` `late_line`: frame line counts direct views against fills. It is inside the `late()` guard, same place as the NVIDIA line.

`SLOT_VIEWS` is unchanged. Constant views are not written into a root SRV table.

## Flag

`VICTORY_DIRECT_CONSTANTS=1` turns the direct path on. Unset, or any other value, keeps today's fill. Kelvaroq's own patch is on unless `=0`. This port stays off until a game compares the two, matching the NVIDIA first land (`is_some_and(|v| v == "1")`). The flip, when a game agrees, is that test to `is_none_or(|v| v != "0")` in `direct_constants()`, plus the frame-line wording.

## Renderer port

`VICTORY_PORT_CONSTANTS=1` (`port.rs`, default off) places the constant ring in a host heap of the title's 32-bit graphics memory. `direct_constant` does not bind those views:

- `port::wanted(address, rounded)` is true for a range that lies entirely below 4 GiB while the port switch is on. The direct path returns before `shadow::find`, so it does not open the ring as a side effect of a table constant.
- If a rounded view steps past 4 GiB and `find` still returns an in-place shadow the port placed (`in_place` and `port::on()` and the address is below 4 GiB), the fill stays as well.

Those views count as fills. With the port switch off, `wanted` is false and every other address can take the copy.

## Piecewise fill waits — skipped

`engine-amd` has no `fill_ahead` module. NVIDIA `7a8681c` rewrites that module (`WAITING` / `ANY_WAITING` / `ahead(src, len)`) and two `blocked_by` call sites, and it is wired through landing (`landing`, `shaders_write` / `wrote`, `read_into`, `STARTED`). AMD `blocked_by` waits on `read_blocked` with no per-piece set and no `VICTORY_FILL_WAIT` switch. Bringing the module across would be a new subsystem in `host.rs`, not a localized edit. This port does not add it. `VICTORY_FILL_WAIT` is unchanged because it does not exist here. The direct-constant bind is the half that lands.

## Compile

`CARGO_TARGET_DIR=C:\vt-amd`, from the worktree:

- `cargo check -p victory-gpu` — finished

No game run.

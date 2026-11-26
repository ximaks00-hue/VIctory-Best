# Vertex console_ops + WATCH_APART

Donor: proneonn/Vertex `33f26c4` (GPL-3.0-or-later), local `d:\GTA 6 inD3X\Vertex`. Credit: **proneonn**. Analysis: `analysis/repos/20-Vertex.md`.

`Launcher.cmd` / `start.ps1` were not copied.

## Landed

### `console_ops` (both loaders)

`crates/victory-loader/src/console_ops.rs` plus `console_ops/decode.rs` and `console_ops/tests.rs`. `lib.rs` declares `mod console_ops` on Windows.

The `#UD` handler still calls `console_insn::emulate` first. Counted `clzero` loops (NVIDIA's 15-byte `ClzeroStep`, AMD's loop in `console_insn`) stay on that path. When it returns continue-search, `console_ops::emulate` runs: `clzero` / `clwb` (including a whole loop in one exception), `rdpru`, `monitorx`, `mwaitx`, `rdpid`, SSE4a `extrq` / `insertq`. `ud2` and a `clzero` of memory that is not writable are left to the existing crash report. The inline `emulate_amd_only` path is unchanged and still runs if both emulators decline.

Unit tests from the donor compile and pass on both trees (25, filter `console_ops`). They drive a synthetic `CONTEXT`; they do not need the CPU to implement the opcode, except `sse4a_matches_this_cpu_when_it_has_it`, which skips when SSE4a is absent.

### `VICTORY_WATCH_APART=1` (NVIDIA, opt-in, default off)

In `engine/crates/victory-gpu/src/watch.rs`, `writes` takes `GetWriteWatch` off the journal. Overlapping page ranges wait (`ApartClaim`). `ask_ahead`, `ask_once`, `ask_ahead_done`, and `ask_once_end` hold `APART_GATE` for writing so a side-by-side asking cannot reset bits before that answer is in the journal. The gate is re-entrant on the thread that already holds it (`ask_once` calls `ask_ahead`).

The guards stay under the journal. The rest of this file already takes the guards' lock while holding the journal (`ask_ahead`, `publish`). Asking the guards off the journal would invert that order. With the switch off, `writes_as` is the previous function.

### AMD watch

`engine-amd` already asks different pages side by side: `Asking` holds only the overlapping range, and `GetWriteWatch` does not run under the journal. `VICTORY_WATCH_APART=1` logs that once. It does not add a second claim table. `PORT_GUARD` `Claims`, `BUSY`, and range Mapping are untouched. Unset, behavior is unchanged.

## Deferred

- Vertex product launcher (`Launcher.cmd`, `start.ps1`)
- Replacing `console_insn` with `console_ops` (would drop counted `clzero` loops already in Best)
- Running the guards off the journal on NVIDIA (lock-order hazard with `ask_ahead` / `publish`)
- A second AMD claim map beside `Claims`

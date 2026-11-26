# Kelvaroq 0046 null-event fence wait

Surgical port of the null-event wait from fablinoo/kelvaroq patch `0046-async-present-frame-waits` onto both engines. GPL-3.0-or-later, same terms as both trees. No game files. `Held::Present` was not replaced with `Box<dyn FnOnce()>`. Patch `0048` (present default on) was not applied.

Work was done in worktrees so `feat/kelvaroq-watch-reservation` on the engine checkouts was not checked out or overwritten:

- `d:\GTA 6 inD3X\vt-fence-engine` from `engine` `main` `4316f4b`
- `d:\GTA 6 inD3X\vt-fence-amd` from `engine-amd` `main` `68d8269`

## Commits

| Tree | Branch | Base | Commit |
| --- | --- | --- | --- |
| `engine` | `feat/kelvaroq-fence-null` | `4316f4b` Merge branch `feat/kelvaroq-mesh-launch` | `14917467926fdd1a0b7164c47f8b8ee99d5fbe8e` |
| `engine-amd` | `feat/kelvaroq-fence-null` | `68d8269` Hoist indirect clamps… | `6ec622994f562c844d69d7b142c5cdf78bfa302c` |

## Landed

`set_event_on_completion`, when the title passes a null event and the gate below is on:

- `CreateEventW` of a private auto-reset event, registered like a title-supplied waiter
- `WaitForSingleObject` with a 4 ms timeout
- on timeout, read the mapped fence word (`value` with `Acquire`); if it has reached the waited value, return `S_OK` without `set()`
- deregister the handle and `CloseHandle`
- `E_OUTOFMEMORY` if the event cannot be created, `E_FAIL` if the wait fails

While the gate is off, the old path stays: `settle_for_fence` when `host::late()`, otherwise `E_NOTIMPL`. The unit test asserts `E_NOTIMPL` only when the gate is off, so a run with the gate on does not block inside that test.

### NVIDIA (`engine`)

Gate: existing `present_behind()` (`VICTORY_ASYNC_PRESENT=1` or `alt`, and only when `behind()` and `late_free_present()` already hold). The function is now `pub(crate)` so `fence.rs` can call it. Its default is unchanged: off unless the variable is set. `queue.rs` `Held::Present(texture, state, frame)` is untouched.

### AMD (`engine-amd`)

Gate: existing `queue::line_on()` (`behind::on()`, `VICTORY_ASYNC_SUBMIT` on unless `=0`). Presents already sit in that line. No `VICTORY_ASYNC_PRESENT` was added.

## Not ported

- Kelvaroq `Held::Present(Box<dyn FnOnce()>)` and the queue-worker rewrite (~70 hunks).
- `frame_wait.rs` and the `host.rs` / `queue.rs` / `lib.rs` timing hooks. That module is a diagnostics weave, not a few lines next to the wait, so the `frame_wait::time(FenceLanding)` call was omitted.
- `0048` present-default flip. NVIDIA present stays opt-in. AMD submit default was already on and was not edited.

## Check

`cargo check -p victory-gpu` and `cargo check -p victory-gpu --tests` finished for both trees.

- NVIDIA: `CARGO_TARGET_DIR=C:\vt-eng` from `d:\GTA 6 inD3X\vt-fence-engine`
- AMD: `CARGO_TARGET_DIR=C:\vt-amd` from `d:\GTA 6 inD3X\vt-fence-amd`

Tests were typechecked only. The GPU was not run.

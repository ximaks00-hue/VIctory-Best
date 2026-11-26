# Vice-Tay ambient band and in-place clamp order

Donor: TaynanGT/Vice-Tay `a252348` (GPL-3.0-or-later), `ambient.rs` `VICTORY_AMBIENT_RT` and `draw.rs` `VICTORY_PORT_CONSTANTS_ORDER` / `_ALONE`. Both `engine/` and `engine-amd/`. Opt-in. Unset leaves the previous path. Not wired into Play.

## `VICTORY_AMBIENT_RT=<least>,<most>[,<level>]`

Unset: off. The stand-in still stays off while `builder_runs()` is true.

Set:

- `VICTORY_AMBIENT` unset, `0`, or `off` uses `level` as the estimate share (default 0.8). An explicit ambient share is kept.
- The stand-in stays on while the ray builder runs.
- While the builder runs, leftover resolve light is kept between `least` and `most` times the estimate. Otherwise the floor stays 1 and the cap stays 4.
- A missing `most` is 4, and never under `least` or `0.001`. A missing or non-positive `level` is 0.8.

Raise root constants are 19. Sky `gain`, `least`, and `power` stay words 15–17. Word 9 is the cap (`most`). Word 18 (`band`) multiplies the estimate before it is combined with the title’s light. With no ray-tracing band that multiplier is 1, so the combine stays `max(was, found)`.

Unset `VICTORY_AMBIENT_SKY` still follows the stand-in. A band with no sky variable also samples the default sky. `VICTORY_AMBIENT_SKY=off` leaves that sample off.

## `VICTORY_PORT_CONSTANTS_ORDER`

Unset or `0`: off. Any other value: on. Vice-Tay’s switch is on unless `=0`; Best does not turn it on by itself.

On, an indirect execution whose arguments or count sit in an in-place shadow (`Shadow::place`) is not clamped ahead of later shader writes.

- NVIDIA: that execution skips windows, gather, jump-ahead, and `VICTORY_CLAMP_BATCH`. The record is clamped on its own immediately before `ExecuteIndirect`. There is no indirect batch table, so `VICTORY_PORT_CONSTANTS_ORDER_ALONE=0` does not reopen the ahead path. The donor also keeps windows off whenever the order switch holds.
- AMD: the same skip covers windows and hoisted clamps. `_ALONE` unset or any value other than `0` (the donor’s default once the order switch is on) never joins a batch. `=0` may keep a batch that no shader has written since it opened.

`VICTORY_INDIRECT_RAW` and `VICTORY_CLAMP_AFTER_WRITER` still return before that clamp and run the title’s arguments at that point in the list.

The frame line (`descriptor::sync_line`) reports in-place indirect executions and the 1 MiB ranges they came from when any occurred.

## Deferred

4070 Play profile and RTV mismatch log PRs. DualSense HID and the NVIDIA panel are in `_vice_tay_dualsense_panel_port.md`.

## Check

```
cd engine; $env:CARGO_TARGET_DIR='C:\vt-eng'; cargo check -p victory-gpu --message-format=short
cd engine-amd; $env:CARGO_TARGET_DIR='C:\vt-amd'; cargo check -p victory-gpu --message-format=short
```

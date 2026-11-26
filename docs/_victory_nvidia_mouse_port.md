# VIctory-NVIDIA GameInput mouse

Donor: trustno1-coder/VIctory-NVIDIA `12b1d16` (merge #9, HEAD `6a31e43`), GPL-3.0-or-later. The title polls GameInput for mouse movement. Without a mouse device the camera never follows the pointer.

## Landed

Both `victory-hle` trees (`engine/` and `engine-amd/`):

- `MouseState` (40 bytes): buttons, cumulative `position_x` / `position_y`, wheel axes left at zero.
- Device slot `MOUSE` (`PADS + 2`), kind `0x20`, reading vtable `0x80` `mouse_state`.
- Poll reads `Source::mouse`. A disconnect clears that slot’s history. `FindDevice` by id hides the mouse while it is disconnected.
- Windows host samples the cursor in our foreground window (`GetCursorPos`, `ScreenToClient`, `GetClientRect`) and the three buttons. Focus loss drops the device so motion in another window does not spin the camera. Wheel rotation is not reported.
- `VICTORY_GAMEPAD_MOUSE=0` leaves the device out. Unset is on, including Safe. Play does not set the variable.
- `windows-sys` feature `Win32_Graphics_Gdi` on each `victory-hle`.
- Tests: `mouse_motion_clamps_to_client_and_resets_on_focus_loss` in both. Readings and connect/disconnect callbacks: NVIDIA per-slot path (`mouse_readings_and_callbacks`); AMD both pad modes (`mouse_readings_and_callbacks_in_both_pad_modes`), because the mouse update runs before the one-pad return.

DualSense HID (`dualsense.rs`, `Host::pad`) is unchanged.

`engine/` has no one-pad mode. The mouse slot is independent of pad merging on AMD, so one-pad still sees the mouse.

## Checks

`cargo check -p victory-hle --message-format=short` finished clean for `engine/` (`C:\vt-eng`) and `engine-amd/` (`C:\vt-amd`).

`cargo test -p victory-hle --lib mouse`: NVIDIA `engine/` — `mouse_motion_clamps_to_client_and_resets_on_focus_loss` and `mouse_readings_and_callbacks` passed. AMD `engine-amd` lib tests do not compile: `media.rs` tests `use super::*`, which imports a function named `host` and hides the recursive `files::host!` arm. That failure is in `files.rs` / `media.rs`, not this splice. `cargo check` of AMD `victory-hle` still succeeded.

## Deferred

- `VICTORY_WINDOWS_BAR_MB` — already in both Best trees. Not copied again.
- `play-nvidia.ps1` BAR auto under 24 GB, and the landing-split / 16 GB BAR PRs — product recipes, not this HLE splice.

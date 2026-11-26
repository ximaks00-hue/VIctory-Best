# Vice-Tay DualSense HID and NVIDIA panel

Donor: TaynanGT/Vice-Tay `a252348` (GPL-3.0-or-later). DualSense reader is the donor file. The on-screen panel mirrored into NVIDIA is the AMD host panel already in Best (`engine-amd`), not Vice-Tay’s colour HUD. Ambient band and `VICTORY_PORT_CONSTANTS_ORDER` were already landed (`_vice_tay_ambient_order_port.md`).

## DualSense

Both engines: `crates/victory-hle/src/modules/gameinput/dualsense.rs`, wired from `gameinput.rs` `Host::pad`. No extra crates. `windows-sys` HID, device-interface, and overlapped I/O features were added on each `victory-hle`.

`VICTORY_DUALSENSE` matches the donor (read once at startup):

| Value | Behaviour |
|---|---|
| unset | **Auto.** HID is used only while XInput reports no pad. A remapper that also exposes the pad as XInput wins, so the pad is not read twice. |
| `0` | HID off. XInput only. |
| `1` | Both. Each HID pad keeps its slot across USB/Bluetooth reconnect unless that slot is an XInput pad. |

USB and Bluetooth for one pad are one connection (pairing report address). A quiet Bluetooth pad is dropped and scanned again. Cross / circle / square / triangle map to A / B / X / Y. Options is Menu. Create and the touchpad click are View. Rumble stays XInput; a HID-only pad does not rumble.

DualSense Edge (`0x0DF2`) is accepted as the same standard report. Adaptive triggers, haptics, and the extra Edge buttons are not implemented. That needs no extra dependency.

Play does not set `VICTORY_DUALSENSE`. Auto is the binary default, including Safe.

## NVIDIA `VICTORY_PANEL`

`engine/crates/victory-gpu/src/host/panel.rs` is the AMD text panel, behind `feature = "diagnostics"` (diag builds). `VICTORY_PANEL` unset or `0` is off. Any other value is on at start. F3 toggles it while a window of this process is in front. The box is copied onto the swap chain after the FPS counter. Release builds have no panel module, so the variable does nothing there.

The frame line still zeroes the counters. `Meter::line_due` samples them on the present that is about to log.

Vice-Tay’s colour HUD (`gpu_load`, frame-time graph, `submitted` fence) was not copied. Best NVIDIA present has no matching recorder fence, and AMD already had the diagnostics text panel.

AMD already drew that panel. Its Play script did not turn it on.

## Play

Default **off**, including Safe. Nothing in Safe sets `VICTORY_PANEL`.

| Switch | Effect |
|---|---|
| (none) | Panel stays off. |
| `-Panel` | `VICTORY_PANEL=1` |
| `-NoPanel` | `VICTORY_PANEL=0`, after `-More` |
| `-More @{VICTORY_PANEL='1'}` | Same opt-in, unless `-NoPanel` |

Wired in `scripts/Play.ps1`, `scripts/play-best.ps1`, and `engine-amd/scripts/play.ps1`. NVIDIA has no engine-local play script; product Play covers it.

## Deferred

- `-Machine 4070` extended GPU reservation.
- RTV mismatch log PRs.
- DualSense Edge adaptive triggers / haptics.
- Vice-Tay colour HUD.

## Check

```
cd engine; $env:CARGO_TARGET_DIR='C:\vt-eng'; cargo check -p victory-hle -p victory-gpu --message-format=short
cd engine-amd; $env:CARGO_TARGET_DIR='C:\vt-amd'; cargo check -p victory-hle -p victory-gpu --message-format=short
```

The panel module is `diagnostics`-only. A diag-shaped check is `cargo check -p victory-gpu --features diagnostics` in `engine`.

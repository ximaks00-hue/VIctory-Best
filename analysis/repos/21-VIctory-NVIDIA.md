# VIctory-NVIDIA — donor report

`d:\GTA 6 inD3X\VIctory-NVIDIA` · [trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) · HEAD `6a31e43` · GPL-3 · ~119 commits.

## Identity

NVIDIA product amalgamation (7900XTX threading + fork Series S plane + face network). Already credited in Best/VItoriaBr for `DYNAMIC_SLOTS` / present plane lineage. Recent: mouse device PR #9, Windows BAR cap scripts for ≤24 GB RAM.

## Unique vs Best

| Item | Donor | Best | Verdict |
|---|---|---|---|
| GameInput **mouse device** (camera follows mouse) | `gameinput.rs` `12b1d16` | **Landed both** `victory-hle` | **Done** — `docs/_victory_nvidia_mouse_port.md` |
| `VICTORY_WINDOWS_BAR_MB` | Yes | **Already** (both) | Skip |
| `play-nvidia.ps1` BAR auto under 24 GB | Script | Best Residency/REBAR recipes | Later product |
| Landing-split / 16 GB BAR PRs | Recent | Diff before port | Later |

## Order

1. Surgical mouse HLE into both `victory-hle` gameinput modules (+ tests). **Landed** (`12b1d16`). DualSense kept. `VICTORY_GAMEPAD_MOUSE=0` opts out; unset is on.
2. Optionally adopt low-RAM Play hint for `WINDOWS_BAR_MB` without changing Safe defaults. Still later. The env var itself is already in Best.

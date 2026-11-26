# Vice-Tay — donor report

Source: `d:\GTA 6 inD3X\Vice-Tay` · origin `https://github.com/TaynanGT/Vice-Tay.git`  
HEAD `a252348` · GPL-3.0-or-later · ~335 commits (shallow-capable full history present).

## Identity

NVIDIA-first product tree (RTX 4090 / 9950X3D / 48 GB), built on Marvisak/VIctory + victory-fork / 7900XTX lineage (credits list avatarmanz dominant). Standard `crates/` VIctory layout. No game files.

Claims (README, Series S profile): prologue through boat to island playable; latest 30 min world session **median 21.1 fps** (p10–p90 19.1–23.2). Self-reported.

## Unique vs Best NVIDIA (`engine/`)

| Item | Vice-Tay | Best | Verdict |
|---|---|---|---|
| Session / CI measurement docs (`docs/tests.md`, `findings-rtx4090.md`, `measurements.md`) | Strong | Partial | **Adopt method** |
| `VICTORY_AMBIENT_RT=<least>,<most>[,level]` | Yes | **Landed** both, opt-in (`docs/_vice_tay_ambient_order_port.md`) | Done |
| `VICTORY_PORT_CONSTANTS_ORDER` (+ `_ALONE`) | Yes | **Landed** both, opt-in (NVIDIA: no ahead window; AMD: batch only when `_ALONE=0`) | Done |
| DualSense HID (`gameinput/dualsense.rs`) | Yes | **Landed** both engines, donor `VICTORY_DUALSENSE` Auto (`docs/_vice_tay_dualsense_panel_port.md`) | Done |
| `VICTORY_PANEL` + Play `-Panel` / `-NoPanel` / F3 | Play default-on | **Landed** NVIDIA diagnostics text panel (AMD mirror). Play default **off**, including Safe | Done |
| `-Machine 4070` extended GPU reservation | Explicit opt-in | No 4070 Play profile | Later |
| RTV mismatch logs / typed-color pipeline library tests | Recent PRs | — | Later / diagnostics |
| Ownerless view cap / pool small / structured raw / dyn slot return | Documented in `this-fork.md` | Likely already via fork/DexNom line — **diff before port** | Verify then skip or micro-port |

## Not a priority

- README gameplay narrative / screenshot repo links.
- Blind full-tree merge (history is a mash of many authors).

## Suggested Best order

1. `AMBIENT_RT` and `PORT_CONSTANTS_ORDER` landed both engines, default off (`docs/_vice_tay_ambient_order_port.md`).
2. NVIDIA `host/panel.rs` mirrored from AMD; Play `-Panel` opt-in, Safe stays off (`docs/_vice_tay_dualsense_panel_port.md`).
3. DualSense HID landed both engines (donor Auto). 4070 profile still later.

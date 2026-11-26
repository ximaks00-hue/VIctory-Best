# Scarlett / klbf / Percy — tails

Canonical 2026-11-26. GPL-3 runtime sources only; Percy/Scarlett root shells GPL-2 — no copy.

| Source | In Best | Not in Best |
|---|---|---|
| **Percy** `runtime/victory` | stretch (both), overlay blend (**NVIDIA**; AMD has two-plane compose path) | `hold_watchdog` (fragile RVAs), `VICTORY_DESER_DUMP` |
| **ScarlettPort** tip | via Percy stretch/overlay | FSPX/ACCC native, picture packs, `FAIR_DUE` / `TEX_SPAN_PCT`, `OWN_UPSCALER` from missing `over.rs` at shallow tip |
| **klbf** main | `PS_HALVES`, `NAN_GUARD`, `GATE_S` (AMD); **`PAGE_LIST`** opt-in both (`_klbf_page_list_port.md`) | resumable prebuild — **skip** (Best already has warm + `COMPILER_GUARD`) |
| **klbf** beta | — | water physics (vx-layer/XTP), `VICTORY_FRAMEGEN`, `TEXTURE_MAX_DIM` |

## Notes

- Scarlett stretch at ScarlettPort HEAD is absent (`over.rs` missing); living source is Percy.
- `PAGE_LIST` is landed code + knob (`VICTORY_PAGE_LIST=1`); default remains Submit — not a missing port.
- Water / framegen stay beta-only until playtest asks; no silent default-on.

# vilocity — donor report

`d:\GTA 6 inD3X\vilocity` · [voidopcode/vilocity](https://github.com/voidopcode/vilocity) · HEAD `e9b8699` · **native GPL-3** · **compat GPL-2 — no copy**.

## Identity

Two engines in one repo: `native/` (GTA VI / VIctory-like, crates renamed `vilocity-*`) and `compat/` (other GDK titles). Launcher, Discord, mouse clip, DualSense already overlapped with Best wave-2 DualSense/panel.

## Unique vs Best (native only)

| Item | vilocity | Best | Verdict |
|---|---|---|---|
| Luminance histogram **full group sync** on 32-lane (`LuminanceFromHistogram` in `GROUP_SYNC_FULL` default list) | Yes | **Landed** both as `VICTORY_GROUP_SYNC_FULL` (donor default list, including the histogram name) | Done (`docs/_vilocity_histogram_d16_port.md`) |
| `VILOCITY_D16_BITS` | Default on | **Landed** both as `VICTORY_D16_BITS` (default on; `=0` always converts). Gap was image load/gather and typed buffer d16 with no view-kind word | Done |
| `VILOCITY_HALF_VIEWS` | Default on | NVIDIA already records `half_views` with no off switch. AMD has no NVIDIA float-view path | **Deferred** (no missing default-on behavior on NVIDIA) |
| `VILOCITY_SLOTS_AT_SUBMIT` / `MAX_FPS` | Yes | Absent / different | Later product |
| Mouse clip / Esc free | Yes | Partial | Later |
| `compat/` | GPL-2 | — | **Never copy** (not read for this port) |

## Order

1. Map histogram barrier list into Best `victory-shader` emit — done, both trees.
2. Diff D16/HALF_VIEWS vs Best — D16 gap landed; half views already present on NVIDIA.
3. Ignore compat and VILOCITY_ launcher renames except as mapping notes.

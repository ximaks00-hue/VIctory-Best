# New donors triage — 2026-11-27 (batch B)

Nine clones under `d:\GTA 6 inD3X\`. FPS = donor README self-reports. GPL-3 unless noted.

| # | Local | Upstream | HEAD | Niche | Best value |
|---|---|---|---|---|---|
| 20 | `Vertex` | proneonn/Vertex | `33f26c4` | Intel + NVIDIA world | **Top:** Zen `console_ops` + `WATCH_APART` |
| 21 | `VIctory-NVIDIA` | trustno1-coder/VIctory-NVIDIA | `6a31e43` | RTX 5070 product | **Top:** mouse HLE device |
| 22 | `vilocity` | voidopcode/vilocity | `e9b8699` | Dual engine + launcher | **Landed (native):** histogram `VICTORY_GROUP_SYNC_FULL` + `VICTORY_D16_BITS` both engines. `HALF_VIEWS` already on NVIDIA. **compat/ GPL-2 — no copy** |
| 23 | `flamingo` | realblastex/flamingo | `89e131c` | RTX 4070 measure | **Landed:** mesh stride + LDS atomics (both, always on); `VICTORY_OSD` opt-in. Card-copy experiment and Discord not ported |
| 24 | `cblvictoryvi` | cocainebunnylaboratories/cblvictoryvi | `0d6022c` | Picture + water | **Landed:** depth-shaded ambient, opt-in (`docs/_depth_shaded_ambient_port.md`) |
| 25 | `victory-unified` | Itsbatt/victory-unified | `e20f64c` | RTX 3070 mash | **Adopted (script):** `-Profile 8gb` Safe memory subset (`docs/_play_profile_8gb.md`). No engine port |
| 26 | `BRVIctory-ka1qux` | ka1qux/BRVIctory-ka1qux | `05e4d50` | RX 7800 XT | Low–med: list-pool / title-profile hygiene; mouths still open |
| 27 | `VIniVIdiVIci` | KomanderDG88/VIniVIdiVIci | `609765b` | RTX 4060 Ti PR bag | **Scored, not merged:** `docs/_vini_fork_checklist.md` |
| 28 | `Victory-United` | Fayberr/Victory-United | `1b510ae` | Vice-Tay rebrand | **Skip ports** — PROVENANCE: nothing folded yet |

## Ranked Best port queue

1. **Vertex `console_ops`** — **Landed** both loaders (`docs/_vertex_console_ops_watch_apart_port.md`). `console_insn` still runs first; `console_ops` emulates `#UD` when that returns continue-search. Donor tests pass (25).
2. **Vertex `VICTORY_WATCH_APART=1`** — **Landed** NVIDIA, opt-in, default off (`GetWriteWatch` off the journal; guards stay under it). AMD already does this via `Asking`; the env logs once and does not add a claim table beside `PORT_GUARD` Claims.
3. **VIctory-NVIDIA mouse device** — **Landed** both `victory-hle` (`12b1d16`, `docs/_victory_nvidia_mouse_port.md`). BAR auto scripts still later. `WINDOWS_BAR_MB` was already in Best.
4. **vilocity native** luminance-histogram **group barrier** — **landed** both engines as `VICTORY_GROUP_SYNC_FULL` (default list includes `LuminanceFromHistogram`). **`compat/` (GPL-2) was not copied.**
5. **vilocity `D16_BITS`** — **landed** both as `VICTORY_D16_BITS` (default on). **`HALF_VIEWS`** already default-on on NVIDIA (`half_views`); not added on AMD.
6. **CBL / VItoriaBr depth-shaded ambient resolve** — **landed** both engines, `VICTORY_AMBIENT_DEPTH=1` default off (`docs/_depth_shaded_ambient_port.md`). Constant / sky / `AMBIENT_RT` unchanged. Upload scheduler and sky-dome tint not copied.
7. **flamingo** mesh stride + LDS atomics + OSD — **Landed** (`docs/_flamingo_skinning_osd_port.md`). Stride and LDS always on, both trees. `VICTORY_OSD` default off; Play `-Osd` sets `=1`. Runs 237–238 (every buffer copy on the card) not ported. Discord not ported. Dump hooks deferred.
8. **victory-unified** RTX 3070 Play recipe — **adopted** as `-Profile 8gb` / `rtx3070` (`docs/_play_profile_8gb.md`). Safe keeps `ASYNC_SUBMIT` off and does not set `PORT_GUARD`, `PORT_JOURNAL`, or `INPLACE`. `HOIST_CLAMPS` was already in Best AMD.
9. **VIni** credit table — **scored** (`docs/_vini_fork_checklist.md`). Bag not merged. **BRK / United** — watch / skip surgical ports until they diverge from bases already in Best.

## Safe-first

- All new knobs opt-in except correctness that must always-on (mouse device presence, Zen emulation on `#UD`).
- vilocity `compat/` and any GPL-2 path: reference only.

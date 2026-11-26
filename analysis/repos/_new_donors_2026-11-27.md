# New donors triage — 2026-11-27

Cloned under `d:\GTA 6 inD3X\`. Self-reported FPS from READMEs — not Best playtest.

| # | Local | Upstream | HEAD | License | Best value |
|---|---|---|---|---|---|
| 17 | `Vice-Tay` | TaynanGT/Vice-Tay | `a252348` | GPL-3 | Measure discipline + NVIDIA product deltas |
| 18 | `VIctory-RDNA` | XaviFortes/VIctory-RDNA | `2c5a395` | GPL-3 | **`PORT_BUFFERS` landed** AMD opt-in; **DynamicBits + `land_many` landed** both (`docs/_victory_rdna_dynamicbits_land_many_port.md`) |
| 19 | `VI-BR-PORT` | edsuuu/VI-BR-PORT | `a31b9b1` | GPL-3 | NVIDIA 8 GB / RT-miss / face bake / card compare join |
| — | `kelvaroq-stellarr` | stellarr-studio/kelvaroq | `e062a82` | GPL-3 | **Same tip as** `fablinoo/kelvaroq` — remote rename only |

## Ranked port queue for Best

1. **VIctory-RDNA `VICTORY_PORT_BUFFERS=1`** (+ GDDR6 keep for big buffers, place_copy/card_steps on in-place) — **landed** AMD opt-in, Safe/`-Port` off (`docs/_victory_rdna_port_buffers_port.md`). NVIDIA deferred.
2. **VI-BR-PORT `VICTORY_RT_MISS=1` + `RT_SKIN` skip + `SKIP_RT_SHADOW`** — **landed** both engines, opt-in (`docs/_vi_br_rt_miss_bake_port.md`).
3. **VI-BR-PORT face bake by name** (`PS_DecorationBlend_*` / `PS_BakeDecorations_*`) — **landed** both; hash-16 list kept.
3b. **VI-BR-PORT `VICTORY_CARD_COMPARE_JOIN`** (`2f59f1d`) — **landed** both, default on (`=0` one pass each) (`docs/_vi_br_card_compare_join_port.md`). Safe Play scripts unchanged.
4. **Vice-Tay `VICTORY_AMBIENT_RT` band** + **`PORT_CONSTANTS_ORDER`** — **landed** both engines, opt-in, default off (`docs/_vice_tay_ambient_order_port.md`). Not measured in Play.
5. **Vice-Tay DualSense HID** and **NVIDIA `VICTORY_PANEL`** — **landed** (`docs/_vice_tay_dualsense_panel_port.md`). Play panel default off (Safe). **4070 profile** and RTV mismatch logs still deferred.
6. **RDNA DynamicBits + parallel `texback::land_many`** — **landed** both engines (`docs/_victory_rdna_dynamicbits_land_many_port.md`). BufferSweep span cache, null templates, and preset defaults still out.
7. **kelvaroq UMA / DXR** — unchanged: deferred until public layer lands (see `_kelvaroq_memory_layer.md`).

## Safe-first notes

- RDNA `rdna-preset.json` `fast` turns on `PORT_GUARD` / `PORT_JOURNAL` / `PORT_BUFFERS` / `INPLACE=2` — **not** Best Safe defaults. Port code opt-in; do not bake into Play Safe.
- BR `CARD_AWAKE=0` / `PORT_CONSTANTS=1` in play recipes — keep opt-in. `CARD_COMPARE_JOIN` is default on in code (donor match); Safe Play does not set it. `=0` is one pass each.
- Do not copy GPL-2 shells from any of these (none observed as primary license).

Per-repo: `17-Vice-Tay.md`, `18-VIctory-RDNA.md`, `19-VI-BR-PORT.md`. Kelvaroq: update remote in `SOURCES.md` + note in `04-kelvaroq.md`.

# VI-BR-PORT — donor report

Source: `d:\GTA 6 inD3X\VI-BR-PORT` · origin `https://github.com/edsuuu/VI-BR-PORT.git`  
HEAD `a31b9b1` · GPL-3.0-or-later · ~62 commits (shallow count).

## Identity

Brazilian NVIDIA **8 GB / wave32** fork (RTX 4060 Ti @ 1080p claimed). Portuguese README. Standard `crates/` VIctory layout. Overlaps the VItoriaBr / Brazil product line but is a **separate** remote with newer RT-skip and 8 GB play recipes.

Claims: Series X ~5.6 fps; Series S cutscene ~18–19 fps, prison ~14 fps — **not playable** by their own bar. Self-reported.

## Unique vs Best NVIDIA (+ VItoriaBr)

| Item | VI-BR | Best NVIDIA | Notes | Verdict |
|---|---|---|---|---|
| `VICTORY_RT_MISS=1` (rays always miss) | Yes | **Landed** both (`docs/_vi_br_rt_miss_bake_port.md`) | Skips broken local RT shadows | Done, opt-in |
| Skip `CSComputeSkinning*` when RT_MISS (`VICTORY_RT_SKIN=1` restores) | Yes | **Landed** both | Big GPU save claim (~6.8→10.9 fps Series S) | Done, with RT_MISS |
| `VICTORY_SKIP_RT_SHADOW=1` | Yes | **Landed** both | Sun/light RT shadow passes out | Done, opt-in |
| Face bake by **name** (`PS_DecorationBlend_*`, `PS_BakeDecorations_*`) | `pipeline.rs` `bakes()` | **Landed** both, hash-16 list kept | Black cutscene faces | Done, always on |
| `VICTORY_PORT_CONSTANTS=1` | Play recipe | **Already in Best** | — | Skip |
| `VICTORY_CARD_COMPARE_JOIN` | Default-on in BR (`=0` a pass each) | **Landed** both, same default (`docs/_vi_br_card_compare_join_port.md`) | Neighbouring card compares one pass (`2f59f1d`) | Done, default on |
| `VICTORY_CARD_AWAKE=0` in play | Recipe | Best has awake helper on AMD path | Preset idea | Later |
| `VICTORY_SHOW_AFTER` | Default **on** in BR | Present; Best default **off** unless set | Product default debate | Later (Safe: keep off or document) |
| `VICTORY_KEYS_FILE` / `VICTORY_ICON` | Yes | Absent / partial | Scripting UX | Later |
| Compact dirty lists when full | README | Verify vs Best overflow behaviour | Diff first | Verify |
| Present plane compose / 16-bit face moves / wave64-on-32 | README | Many already via Percy/overlay / shader line | Diff before port | Verify → skip |

## Suggested Best order

1. ~~Port RT_MISS + skin skip + SKIP_RT_SHADOW~~ — landed both engines, opt-in (`docs/_vi_br_rt_miss_bake_port.md`). AMD had the same dispatch and node-test paths.
2. ~~Port name-prefix `bakes()` alongside existing hash list.~~ — landed both; hash-16 list kept.
3. ~~Port `VICTORY_CARD_COMPARE_JOIN` (`2f59f1d`).~~ — landed both, default on (`=0` a pass each). Dirty-list compact still to diff.

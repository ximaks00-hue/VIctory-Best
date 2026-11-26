# VIniVIdiVIci — donor report

`d:\GTA 6 inD3X\VIniVIdiVIci` · [KomanderDG88/VIniVIdiVIci](https://github.com/KomanderDG88/VIniVIdiVIci) · HEAD `609765b` · GPL-3 · ~147 commits.

## Identity

victory-fork merge bag on RTX 4060 Ti with explicit credit table (wave64→32, memory bounds, helper lanes, KLBF texture refresh, Series S plane, 8 GB textures, etc.). ~6.2–6.7 fps first room (self). No FPS claim for own changes.

## Verdict

**Checklist written, bag not merged.** `docs/_vini_fork_checklist.md` scores each README credit row as Landed, Partial, or Missing against Best. Missing rows are not new ports. Knobs Best already sets (`CARD_AWAKE` on AMD, `MESH_LAUNCH` / `HEAP_WORKER` on `-Unsafe`, `STRETCH=0` on AMD Safe) stay as they are. `TEXTURE_DROP_MIPS` is not in the engines, so it is not a Play one-liner.

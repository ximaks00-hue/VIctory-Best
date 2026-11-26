# victory-unified — donor report

`d:\GTA 6 inD3X\victory-unified` · [Itsbatt/victory-unified](https://github.com/Itsbatt/victory-unified) · HEAD `e20f64c` · GPL-3 · ~272 commits.

## Identity

AI-assisted mash of fork + Belobug + DexNom + 7900XTX ports, tuned RTX 3070 8 GB.

## Unique vs Best

Most listed features already in Best (ambient, helper lanes, ports 1–7, `HOIST_CLAMPS` on AMD). Value is **RTX 3070 8 GB Play recipe** and changelog as a checklist, not new primitives.

## Verdict

**Recipe adopted** as `-Profile 8gb` / `rtx3070` on `scripts/Play.ps1` (`docs/_play_profile_8gb.md`). Safe subset only: `CARD_WINDOWS_MB=256`, `TEXTURE_ROOM_PERCENT=95`, and on `-Unsafe` NVIDIA the buffer widen goes back to 1 MB / 1024 MB. `ASYNC_SUBMIT`, `PORT_GUARD`, `PORT_JOURNAL`, and `INPLACE` stay off in Safe. No engine diff. The donor launcher's hardcoded `E:\gta` path was not copied.

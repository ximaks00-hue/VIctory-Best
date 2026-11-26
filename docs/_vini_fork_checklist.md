# VIniVIdiVIci credit checklist

Donor: KomanderDG88/VIniVIdiVIci HEAD `609765b` (GPL-3.0-or-later). Source: `docs/fork-changes.md` and the README credit table (moved from the README on 26 November 2026). The fork follows victory-fork through `e4245f3` and reports 6.2–6.7 fps in the first room. It claims no frame-rate gain for its own changes.

This is a status map. The bag was not merged. Nothing in this slice adds an engine port. A Missing row is a Play default only when Best's engines already read that exact knob.

Status means the Best trees (`engine/`, `engine-amd/`, and `scripts/Play.ps1`), not VIni's machine.

| Credit | Best | Note |
|---|---|---|
| 64 lanes → 32 ([#854](https://github.com/fxceless/victory-fork/pull/854)) | **Landed** | NVIDIA translator runs wave64 compute as host waves of 32. |
| Memory boundaries ([#846](https://github.com/fxceless/victory-fork/pull/846)) | **Partial** | 64 KiB is the page unit. The wide load/store-per-page change was not re-audited. |
| Pixel helper lanes (Vax `0601955`) | **Partial** | `VICTORY_PS_QUAD_READS` is default on. The `v_readfirstlane` waterfall commit is not tagged on its own. |
| Texture refresh (klbf `74315e7`) | **Partial** | Page-list and texture refresh exist. The overflow full-revisit is not a separate port. |
| Upscaler programs ([#258](https://github.com/fxceless/victory-fork/pull/258)) | **Missing** | FSPX images are not in Best (`over.rs` absent). |
| Series S second plane ([#188](https://github.com/fxceless/victory-fork/pull/188)) | **Landed** | Overlay plane is blended on present. |
| Textures on an 8 GB card (`VICTORY_TEXTURE_DROP_MIPS`, [#610](https://github.com/fxceless/victory-fork/pull/610)) | **Missing** | Neither engine reads the knob. Not a one-line Play default. The 8 GB profile uses windows and texture room instead (`_play_profile_8gb.md`). |
| Census / skip write-combine fetch ([#868](https://github.com/fxceless/victory-fork/pull/868)) | **Missing** | `VICTORY_CENSUS` and `VICTORY_SKIP_WC_BACK` are absent. |
| One view per section ([#231](https://github.com/fxceless/victory-fork/pull/231)) | **Missing** | `VICTORY_XMEM_PERSISTENT_VIEW` is absent. |
| Unattended runs (this fork) | **Partial** | `VICTORY_KEYS` exists. Hold-until-read, `VICTORY_KEYS_READS`, and the repeat syntax do not. |
| Indirect-light stand-in (Belobug / [#917](https://github.com/fxceless/victory-fork/pull/917)) | **Landed** | Play sets `VICTORY_AMBIENT`. Depth-shaded resolve is a separate opt-in (`VICTORY_AMBIENT_DEPTH`). |
| Title memory in place (`VICTORY_STRETCH`, [#1127](https://github.com/fxceless/victory-fork/pull/1127)) | **Partial** | AMD engine, default on there. Safe Play sets `VICTORY_STRETCH=0`. NVIDIA has no `VICTORY_STRETCH`. Not the same as `VICTORY_INPLACE`, which stays off. |
| Integer render-target blend ([#1152](https://github.com/Marvisak/VIctory/pull/1152)) | **Landed** | Both engines turn blending off on integer targets. |
| Textures past card memory (`VICTORY_TEXTURE_SPILL`) | **Missing** | Knob absent. |
| Descriptor-heap pass ([#1043](https://github.com/fxceless/victory-fork/pull/1043), [#1190](https://github.com/fxceless/victory-fork/pull/1190)) | **Partial** | Heap-lock and marked-pass knobs exist. The two PRs were not diffed as a pair. |
| Card windows counted once ([#1250](https://github.com/fxceless/victory-fork/pull/1250)) | **Partial** | `VICTORY_CARD_WINDOWS_MB` exists (default 0). `-Profile 8gb` sets 256. The single-reservation race fix was not diffed. |
| Short texture instead of black (`VICTORY_TEXTURE_SHORT`) | **Missing** | Knob absent. |
| Staging release (`VICTORY_STAGING_RELEASE`) | **Missing** | Knob absent. |
| Console thread ticket ([#1261](https://github.com/fxceless/victory-fork/pull/1261)) | **Missing** | `VICTORY_THREAD_TICKET` is absent. |
| Raw view stays inside its buffer ([#1266](https://github.com/fxceless/victory-fork/pull/1266)) | **Partial** | Raw views exist. The past-the-end clamp was not confirmed. |
| Zero-byte constant view ([#1260](https://github.com/fxceless/victory-fork/pull/1260)) | **Partial** | Constant views are capped at 64 KiB. The zero-byte path was not confirmed. |
| Dynamic descriptor slots (`VICTORY_DYNAMIC_SLOTS`) | **Partial** | AMD engine reads it. NVIDIA does not. Play does not set it. Left off. |
| Copies on the card (`VICTORY_CARD_STEPS`) | **Partial** | AMD engine only. `engine-amd/scripts/play.ps1` sets `2`. Product `play-best.ps1` does not. Left off. |
| Skin-bake sources (`VICTORY_BAKE_SOURCES`, [#1264](https://github.com/fxceless/victory-fork/pull/1264)) | **Landed** | Knob is in the NVIDIA draw path, off unless set. Face bake by name is separate and on. |
| 2 MiB sections (`VICTORY_SECTION_MB`, [#1274](https://github.com/fxceless/victory-fork/pull/1274)) | **Missing** | Knob absent. |
| Buffer copies released with the view heap ([#1276](https://github.com/fxceless/victory-fork/pull/1276)) | **Partial** | View heaps are released. This leak fix was not diffed. |
| Fair upload order (`VICTORY_FAIR_DUE`) | **Missing** | Scarlett tails left it out. |
| Cap on room kept for copies not made (`VICTORY_CARD_ROOM_KEPT_MB`) | **Missing** | Knob absent. |
| Full-screen pipeline workers (`VICTORY_SCREEN_WORKERS`) | **Missing** | Knob absent. |
| DispatchX thread counts ([#1292](https://github.com/fxceless/victory-fork/pull/1292)) | **Missing** | `VICTORY_DISPATCH_THREADS` is absent. |
| Structure-builder pipelines ahead (this fork) | **Missing** | Not a Best switch. |
| Address stores only ([#916](https://github.com/fxceless/victory-fork/pull/916)) | **Missing** | `VICTORY_ADDRESS_STORES` is absent. |
| Render scale / own upscaler | **Partial** | AMD loader reads `VICTORY_RENDER_SCALE` (0.5–1.0). Play does not set it. `VICTORY_OWN_UPSCALER` is absent. |
| AMD-only instruction census (this fork) | **Partial** | `console_ops` answers `#UD`. A per-kind per-second census line was not confirmed. |
| Placed-view shape leak (Vice-Tay #27) | **Missing** | `VICTORY_OWNERLESS_VIEWS` is absent. |
| Heap identity / per-heap remap / alias hold ([#1324](https://github.com/fxceless/victory-fork/pull/1324), [#1333](https://github.com/fxceless/victory-fork/pull/1333), [#1336](https://github.com/fxceless/victory-fork/pull/1336)) | **Partial** | #1324 and #1336 are in both engines. `VICTORY_REMAP_PER_HEAP` was not found. |
| Mesh launch (kelvaroq 0041) | **Landed** | `-Unsafe` already sets `VICTORY_MESH_LAUNCH=1` on both vendors. Safe does not. |
| Ray-trace skinning skip (`VICTORY_RT_SKIN_SKIP`) | **Partial** | The Best name is `VICTORY_RT_MISS` (off unless set), with `VICTORY_RT_SKIN=1` to run those passes. Play does not set `RT_MISS`. |
| Builder cost (`BVH_NAMED_WRITES`, `BVH_BOUNDS`, `BVH_FENCES`) | **Partial** | AMD `BVH_BOUNDS` and `BVH_FENCES` default on. `BVH_NAMED_WRITES` was not found. |
| NaN scrub / loop limit / early depth | **Partial** | `VICTORY_SHADER_LOOP_LIMIT` exists. `VICTORY_NAN_SCRUB` and `VICTORY_SHADER_EARLY_DEPTH` do not. `NAN_GUARD` is a different knob. |
| Patch `clwb` / waits / `clzero` (this fork) | **Partial** | AMD loader: `VICTORY_PATCH_WAITS` and `VICTORY_PATCH_CLZERO` default on when unset. `VICTORY_PATCH_CLWB` was not found. NVIDIA uses emulation, not these patches. Defaults were not flipped. |
| Guards, refresh runs, heap rescan, land aside | **Missing** | `GUARD_OUTSIDE`, `GUARD_RUNS`, `HEAP_RESCAN_SPREAD`, and `LAND_ASIDE` are absent. |
| Skip unchanged windows / merge submissions | **Missing** | `WINDOW_SKIP_SAME` and `MERGE_SUBMISSIONS` are absent. |
| Unmake quiet / compute-pipeline wait / card awake | **Partial** | AMD Play already sets `VICTORY_CARD_AWAKE=1`. NVIDIA has no `CARD_AWAKE`. `UNMAKE_QUIET` and `PIPELINE_COMPUTE_WAIT` are absent. |
| Drop GPL-2 XCL emulator ([#1057](https://github.com/fxceless/victory-fork/pull/1057)) | **Landed** | Best does not carry xcl. The console handler and `console_ops` do the work. |
| Pipeline workers ([#955](https://github.com/fxceless/victory-fork/pull/955)) | **Partial** | AMD engine reads `VICTORY_PIPELINE_WORKERS`. Play does not set it. Left off, matching VIni. |
| Title watchdog ([#959](https://github.com/fxceless/victory-fork/pull/959)) | **Missing** | `VICTORY_NO_WATCHDOG` is absent. Percy `hold_watchdog` was already refused. |
| Test stability | **Landed** | Nothing to merge. Engine tests stay in the trees. |
| Black-face texture fixes (`e4245f3`) | **Partial** | `VICTORY_PAGE_WRITES` and the card `no_room` retry are in. The rest of that merge was not pinned. |
| Exact cascade shadows ([#1002](https://github.com/fxceless/victory-fork/pull/1002)) | **Missing** | `VICTORY_SHADER_CASCADE_EXACT` is absent. |
| Render targets across list cuts ([#1371](https://github.com/fxceless/victory-fork/pull/1371)) | **Missing** | `VICTORY_RT_SNAPSHOT` is absent. |
| More ray-only skips | **Partial** | Same `VICTORY_RT_MISS` family (`RT_RESOLVE`, `ACTIVATE_RAYS`, skin/hair VB). `VICTORY_HAIR_VB_SKIP` as its own name was not found. |
| Alt-turn flip ([#1341](https://github.com/fxceless/victory-fork/pull/1341)) | **Missing** | `VICTORY_ALT_FLIP` is absent. |
| RAM trim ([#1286](https://github.com/fxceless/victory-fork/pull/1286)) | **Missing** | `VICTORY_RAM_TRIM` is absent. |
| Window reuse / cold skip | **Missing** | `VICTORY_WINDOW_REUSE` and `VICTORY_COLD_SKIP` are absent. |
| Heap worker chain ([#1290](https://github.com/fxceless/victory-fork/pull/1290)) | **Partial** | `-Unsafe` already sets `VICTORY_HEAP_WORKER=1` (NVIDIA always in that mode; AMD with it). The chained pass was not diffed. |
| Keys file / null samples (this fork) | **Missing** | `VICTORY_KEYS_FILE` was already left out of the VI-BR port. `VICTORY_NULL_SAMPLES` is absent. |

## Already a Play line (do not add another)

- `VICTORY_CARD_AWAKE=1` on AMD Play.
- `VICTORY_MESH_LAUNCH=1` and `VICTORY_HEAP_WORKER=1` on `-Unsafe`.
- `VICTORY_STRETCH=0` on AMD Safe. Unsafe AMD leaves the engine default (on).
- `VICTORY_PIPELINE_WORKERS`, `VICTORY_DYNAMIC_SLOTS`, and `VICTORY_RENDER_SCALE` are real AMD knobs. Play leaves them unset. This slice does not turn them on.
- `VICTORY_TEXTURE_DROP_MIPS` is not one of those. The engines do not read it.

Victory-fork switches that VIni inherited from merges (`CHANGED_RUNS`, `DISPATCH_SPREAD`, `SETTLE_ROOM`, `PARALLEL_REFRESH`, `CLAMP_LEAN`, `LOOKUP_CACHE`, `TEXTURE_BACK`, `BAKE_SOURCES`, and the rest of that list) are already in the Best engines where those names were found. They were not retuned.

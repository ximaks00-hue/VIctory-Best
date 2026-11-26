# VIctory-Best full audit (executive)

**Date:** 2026-11-26 (refresh after remaining-fixes wave)  
**HEADs:** see `docs/PROGRESS.md` (tip of `engine/` / `engine-amd/`)  
**Artifacts:** `C:\vt-eng\diag\victory.exe`, `C:\vt-amd\diag\victory.exe` (see `docs/_rebuild_diag.md`)  
**Detail:** `docs/_gap_audit.md`, `docs/COMPATIBILITY.md`, `docs/_remaining_fixes.md`, `docs/_critical_triage.md`

## What is fixed (landed)

- **Stability:** fence wait harden + RTV/DSV fence-retire; NVIDIA fill_ahead default-wait; host! soft-fail; descriptor `record_key` probe; residency critical caps; Best **Safe by default** (`ASYNC_SUBMIT=0`; `-Unsafe` for aggressive).
- **Writeback:** gated `VICTORY_WRITEBACK=1` (default **off**); NVIDIA range Mapping; AMD Owners + global Mapping kept.
- **AMD PORT:** CBV / GUARD host plan / JOURNAL heaps + Notes 64-shard; OUTPUT/scale; Claims/GUARD_HOT still deferred.
- **Ambient sky** both engines: raise samples the captured paraboloid (`docs/_sky_raise_sample_port.md`); cool_fox LOD undef; victory-fork +4 on NVIDIA.
- Historical ranks 1–11 + POPS/release_tables/0061/SHOW_AFTER/QUICK_FIND still absorbed.

## What remains

| Priority | Item | Notes |
| ---: | --- | --- |
| Critical | ASYNC_SUBMIT UAF pin rewrite | **Landed** `_async_submit_pin_port.md`; engines opt-in `=1`; Safe still off |
| Critical | Device removal `0x887A0005` | Needs dump / DRED playtest |
| Critical | RAYS ~1.5m removal | Keep RT off (`-RayTracing` opt-in only) |
| High | Writeback half-port | AMD global `RwLock<()>`; relay/stall deferred — **not** product default |
| High | xmem `title_used` | Fixed to prefer physical pages (was PagefileUsage) |
| High | No dump / playtest | Best HEADs unmeasured in-game |
| High | Dual-engine fork | signatures / VIEW_ADDRESSES — by design |
| High | Black shadows | Stand-in raise now samples captured sky; RT GI still off, so true traced GI is not back |
| High | `dead_on_edge` | blocked fill_phis; half-port forbidden |
| High | UMA / sync memory ceiling | deferred (0062/0063) |
| Medium | auto-vendor NVIDIA-first | when both GPUs present |
| Medium | `C:\vt-*` elevation | short TargetDir may need admin on locked hosts |
| Medium | PORT Claims / GUARD_HOT | incomplete |
| Medium | no root CI / nested git | Best root local; engines are nested repos |
| Medium | FSR DLL external | `VICTORY_FIDELITYFX_DIR` |
| Medium | wave64 PSO on NVIDIA | known dual-engine debt |

## Intentionally deferred / skipped

| Category | Items |
| --- | --- |
| **Defer** | UMA 0062/0063; xcl UMA (GPL-2); Claims/GUARDS RwLock; writeback relay/stall |
| **Skip** | memory_mark, 0055/0058; dead_on_edge half-port |
| **Blocked** | Full game playtest (no dump) |

## Merge policy

Surgical donor ports + unit tests; dual engines; credit donors; no xcl GPL-2; no blind `git apply`.

```text
Gap source of truth: docs/_gap_audit.md
Feature matrix:       docs/COMPATIBILITY.md
Session HEAD log:     docs/PROGRESS.md
Remaining detail:     docs/_remaining_fixes.md
```

# ASYNC_SUBMIT full pin rewrite (both engines)

Best-local correctness fix (no donor port). Replaces Safe/Unsafe **mitigation-only** story with owned Fill bytes, early Refresh under mapping guards, and Detached title pins through prepare + post-GPU writebacks. Uncommitted in this slice.

## Problem

With `VICTORY_ASYNC_SUBMIT=1`, lists detach and prepare later on `victory-submit`. Deferred steps used to hold **raw title VAs** (`Step::Fill` / late `Refresh` / `Copy` / backs). Title reset/remap/free between submit and prepare → UAF / wrong bytes.

## Layers

| Layer | What | When |
|---|---|---|
| **1 Fill** | `Step::Fill` stores `Arc<[u8]>` snapped in `defer_fill` under `title_memory_reading_range` | Always |
| **2 Refresh** | When async is on (`behind()` / `line_on()`), `defer_refresh` updates the Shadow now under a pin; keeps Arc via `Step::Host` noop | Async on only; sync keeps late Refresh |
| **3 Detached pins** | `HostList::pin_deferred_title` → `Detached._pins: Vec<Reading>` for Copy / remaining Refresh / Texture / Placed / writes / backs | Async on at detach; dropped with Detached after flight writebacks |

## Files

| Tree | Touch |
|---|---|
| `engine/` | `host.rs` (Step::Fill, defer_*, title_ranges, pin_fill_bytes), `list.rs` (Detached._pins), `queue.rs` docs |
| `engine-amd/` | same + `card_steps.rs` / `place.rs` Fill matches, `queue/behind.rs` docs |
| Scripts / docs | `play-best.ps1`, AMD `play.ps1`, STATUS / PROGRESS / COMPATIBILITY / triage / ARCHITECTURE |

## Product

- **Safe** still forces `ASYNC_SUBMIT=0` (+ other stabilisers).
- **Unsafe** sets `=1`; no longer documented as title-addr UAF.
- Enabling ASYNC inside Safe is a later A/B (out of scope).

## Intentional gaps

| Item | Why |
|---|---|
| Fill snapshot at record vs Fill-after-Copy same title src | Rare for CBV; owned snapshot = bytes at record |
| Card-path Fill still names title `src` (AMD) | Addressing into host copies; CPU uses owned bytes; Detached pins cover src |
| Safe default ASYNC off | Product choice until measured A/B |

## Verify

```text
cargo check -p victory-gpu   # engine/     — OK
cargo check -p victory-gpu   # engine-amd/ — OK
```

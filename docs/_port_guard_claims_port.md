# PORT_GUARD claims tail (AMD)

Donor: `VIctory-7900XTX` `crates/victory-gpu/src/watch.rs` (port #6 GUARD tail; tip content is the `c9c932c` era `PORT_GUARD`). Target: `engine-amd/crates/victory-gpu/src/watch.rs` only.

NVIDIA `engine/` has no `PORT_GUARD`. It was not touched.

## Landed (AMD, opt-in)

`VICTORY_PORT_GUARD=1` (exact `1`, default off; A/B via `VICTORY_AB`) now does the tip's shared-lock tail, not only host refresh planning:

- `BUSY` + `Claims` (`wait_for` / `try_one` / `none`; drop clears the bits)
- `PORT6` counters and a real `port_guard_line`
- `VIEWS` + `known_views` / `refused_as_view`: kernel askings skip known view memory (`writes`, `ask_ahead`, `ask_rest`, and Best's reservation `sorted_pages`)
- `GUARDS` is an `RwLock`. `guards()` is exclusive. `guards_shared` / `guards_timed_shared` are the shared readers. Exclusive callers are unchanged when the switch is off
- Block sets are atomic words (`Blocks` over `Bits`), so a shared holder can change a block it has claimed
- Faults go through `open_faulted` (shared lock + ordered claims when the switch is on)
- `publish`, `guard` / `guard_shared`, `protect_claimed` / `protect_run`, `cover`, `protect_alias` follow the tip's claim rules
- `opened` is a `Mutex` of `Opened { at, hot }` with `hot_rest()`

`VICTORY_PORT_GUARD_PLAN` is unchanged: on with port #6 unless set to `0` (plan on the submitting thread).

## Switches

| Env | Default | Meaning |
|---|---|---|
| `VICTORY_PORT_GUARD` | off | Must be exactly `1`. Safe Play and `-Port` do not set it (`-Port` is constants/descriptors only) |
| `VICTORY_PORT_GUARD_PLAN` | on when port #6 is on | `0` keeps the "copy nothing" look on the submitting thread |
| `VICTORY_GUARD_HOT` | `0` (off) | Milliseconds, only if port #6 is on. Tip measured worse when on (guard-6: 45.6 → 47.8 ms/frame). Leave unset |

`PORT_GUARD_IN_TEST` / `HOT_IN_TEST` exist for tests only.

## Best-only behavior kept

- `kept_holes` / `VICTORY_HOLES_KEEP` still remember hole ends. The map sits behind its own mutex so a shared protect can update it
- `views_frame` / `VICTORY_VIEW_RECHECK` still runs under the exclusive lock (no per-block claims; it clears many clean bits). Both `protect` and `protect_run` still skip alias `cover` when recheck is on
- `VICTORY_OPEN_RUNS` stays in `unguard`
- Journal Notes64, `HOLES_KEEP` / `OPEN_RUNS` / `VIEW_RECHECK` / `JOURNAL_FREE`, writeback `Remapping` spans, and `title_memory_reading_range` were not removed
- When `VICTORY_PORT_GUARD` is off, faults, publish, and `guard` take the lock alone, as before

## Still deferred

- NVIDIA `engine/`: no port #6 (no claims, no `VIEWS` skip, no `VICTORY_GUARD_HOT`)
- Turning port #6 on from Safe Play or `-Port`

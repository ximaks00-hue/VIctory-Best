# kelvaroq 0045 watch reservation (both engines)

Landed 2026-11-26 without game files. Source: fablinoo/kelvaroq patch `0045-watch-reservation` (GPL-3.0-or-later).

## Flag

`VICTORY_WATCH_RESERVATION` default **on** unless `=0`. Unset does not fight the existing `watch` tests: they call `writes` / `ask_ahead` / `ask_rest`, not `ask_once`. `=0` is the old path (nearby runs, splits, then one ask per range still outside those runs). `ask_once` itself is not replaced.

`VICTORY_WATCH_STATS` defaults on for the NVIDIA fps line (`asks_per_frame`). `=0` silences it.

## engine (NVIDIA) — `19de3f5`

- `watch.rs`: `ask_reservations` on the submission journal path
- `plaincopy.rs`: short-read page hint (< 256 B) from 0045. `VICTORY_COPY_PLAIN` stays off until `=1`; `VICTORY_COPY_SMALL` defaults on and only matters once plain copy is on
- `host.rs`: fps line via `asks_per_frame`
- `watch/submission_tests.rs`: CPU tests (28 watch-related passed, 1 ignored)

## engine-amd — `19757cd`

- `watch.rs`: `ask_watch_reservations` / `watch_reservation` (names avoid placeholder reservation helpers)
- `watch/submission_tests.rs` included
- Existing watch suite: 49 passed

## Not ported here

- Full 0044 plaincopy module rewrite on AMD (NVIDIA already had plaincopy; only the page hint landed)
- 0062/0063 remap

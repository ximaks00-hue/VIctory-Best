# Belobug hoist clamps and stretch (engine-amd)

Surgical port from `VIctory-Belobug-AMD` `origin/main` (`4f62c2a`, "The ambient light follows the sky by default") onto `engine-amd` branch `feat/belobug-hoist-stretch`. `rx9070xt` was not used. No game files.

## Landed

`VICTORY_HOIST_CLAMPS` (default 7, `0` leaves each clamp before its draw). Modes 1–7 match Belobug: a list of clamps runs before the draws, and mode 7 (the default) puts a UAV barrier between clamps so the indirect budget is charged in draw order. Diagnostics builds also reread `VICTORY_HOIST_FILE` every half second.

- `indirect.rs` — `hoist_mode`, `hoisting`, `CUTS`, `bound_before`
- `host.rs` — `writes` / `count_write`, `clamp_room`, `clamp_unbound`, `clamp_used`, `clamp_end`
- `list.rs` — before a non-dispatch indirect draw the recording is cut; the clamps list is closed into `earlier` so the existing part-by-part submit runs it first
- `draw.rs` — eligible draws clamp on that list. Batches and windows are left for draws that are not hoisted (`VICTORY_HOIST_CLAMPS=0`, dispatches, rectangle lists, modes 0 and 6)

`VICTORY_STRETCH` (default on, `0` off). A title buffer or loose window of at least 4 MiB that is one run of one section is mapped again and opened as a host heap (`OpenExistingHeapFromAddress1`), so shaders read and write the title's pages and that range is not copied back. Wired in `shadow.rs` (`place_stretch`) for both title buffers and loose windows, after the existing in-place paths (`VICTORY_PORT_CONSTANTS`, `VICTORY_INPLACE`).

## Skipped

- No file was replaced wholesale. Belobug's `Arc<HostList>` pool (`spare` / `PARTED`) was not brought over; the cut uses this tree's `fresh_list` and `earlier` parts.
- The query guard (modes below 5 skip the cut while a query is open) was not wired. This tree does not run the title's queries on the host GPU (`query_mark` is empty), so `CUTS[1]` stays 0.
- Belobug's `watch::stretch` walks neighboring views inside a 1 GiB window and opens that whole stretch as one shadow. This tree already records views in `inplace::stretch` / `cover`. The port opens the asked buffer or window when that range itself is one run, aligned out to 64 KiB, and does not replace the window map with one shadow for every neighbor. Ranges that are not one run stay copies.
- `VICTORY_INDIRECT_BATCH` (default on) still clamps draws that are not hoisted. With the hoist default those draws take `bound_before` instead of a batch.

## Compile

`cargo check -p victory-gpu --features diagnostics` with `CARGO_TARGET_DIR=C:\vt-amd` finished the dev profile, exit 0 (about 29s). Not run against a game.

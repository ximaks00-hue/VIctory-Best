# Writeback relay / card-merge / stall

`VICTORY_WRITEBACK` stays default **off**. `=1` filters guest stores and can stall a refresh. Unset keeps today's full-span plant and does not stall `Refresh` / `GpuWrite` on ordinary buffer overlap.

Both `engine/` and `engine-amd/`.

## Stall

`host::blocked_by` on `Step::Refresh` / `Step::GpuWrite`, only when `writeback::on()`:

- `needs_new_snapshot(at, at + len, written)` against Best's flat `written: &[(usize, usize)]` (donor splits buffers and textures).
- A hit returns `WHY_READ` and counts `LATE_STATS[15]` when the caller counts.
- Copy, texture, and (AMD) `place::Waits` arms are unchanged.
- NVIDIA `Step::Fill` stays empty (ASYNC pin: the fill bytes are owned at record).

`#[allow(dead_code)]` is off `needs_new_snapshot`, `changed_since`, and `Owners::declare`.

## Owners on landings

`writeback_owners`: first finished flight is `Owners::single`; later flights `declare` only if `changed_since(first)`.

When the flag is on, that value is passed as `Some(&Owners)` into:

- `relay_land` → `relay_card_back` / `relay_card_inflight` (NVIDIA) and `relay_hand_back`
- `settle` (one merged `hand_back` plus `card_back`, not a per-flight `Owners::single`)
- sync `card_back` (still `Owners::single` of that submission, same as `hand_back`)

When the flag is off, those calls pass `None` and plant the full span.

`published` runs after a relay landing and after a multi-flight settle (the last flight number), as well as after the sync hand-back.

## Stores

`card_merge`, `card_merge_relay`, and `relay_merge` take `owners: Option<&writeback::Owners>`.

Flag on and `Some`: guest bytes go through `owners.publish`. Flag on also skips `put_back_own` (`VICTORY_BACK_OWN_VIEW`) on the NVIDIA relay stores. An own view would still overwrite a remapped page. Flag off keeps `put_back_own` and `write_mapped` / AMD `put_changed`.

## Best-only

- **ASYNC pin.** Fills do not read title at prepare, so the stall hook does not treat `Step::Fill` as a read. Refreshes still can.
- **AMD `place::Waits`.** Left as it was. The new arm is only `Refresh` / `GpuWrite`.
- **AMD `VICTORY_LAND`.** The beside-view jobs (`land_back` / `land_card`) plant outside `publish`. While writeback is on, relay landing uses the sequential `relay_merge` / `card_merge_relay` path instead. Flag off keeps the land jobs.
- **AMD `put_changed`.** There is no `put_back_own`. The off path and a missing `Owners` still use `put_changed` (changed dwords, not a single `write_mapped` of the whole stretch).

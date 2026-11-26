# VI-BR-PORT card compare join

Surgical port of commit `2f59f1d` from `d:\GTA 6 inD3X\VI-BR-PORT` HEAD `a31b9b1` (edsuuu/VI-BR-PORT, GPL-3.0-or-later) into both Best engines. No commit/push.

The compare after each submission's lists hashed one declared range per dispatch. Neighbouring ranges of one copy, in one mode, whose pieces and result dwords follow each other now go in one pass. The same pieces are hashed and flagged at the same places. Safe Play scripts are unchanged: they do not set this variable.

RT miss and face bake by name stay as landed in `docs/_vi_br_rt_miss_bake_port.md`.

## Default

**On unless `VICTORY_CARD_COMPARE_JOIN=0`.** Same as the donor (`is_none_or(|v| v != "0")`). Best was one dispatch per compared range (about 390 a frame in the donor's prison walk). Joining only merges ranges that already share one buffer, one hash buffer, one size, one skew, and one mode, and whose piece indices and result slots abut. `=0` restores a pass each.

NVIDIA keeps its own dispatch (`card_compare_groups`, `card_hashed()`, mode from `flown` only). AMD keeps `card_pass` and the looked-at mode (`flown && !picked`). The in-flight piece fetch on NVIDIA still walks each declared range.

## Landed (both `engine/` and `engine-amd/`)

- `compare_join()` beside `rehash_runs` in `crates/victory-gpu/src/host.rs`.
- The check-list compare loop joins a pending span, then flushes one pass. `CARD_PASSES[2]` counts passes, so the frame line shows fewer compare dispatches when ranges join.

## Deferred

`CARD_AWAKE` defaults, `KEYS_FILE` / `ICON`, `SHOW_AFTER` default flip, dirty-list compact.

## Verify

```text
cd engine; $env:CARGO_TARGET_DIR='C:\vt-eng'; cargo check -p victory-gpu --message-format=short
cd engine-amd; $env:CARGO_TARGET_DIR='C:\vt-amd'; cargo check -p victory-gpu --message-format=short
```

| Tree | `cargo check -p victory-gpu` |
|---|---|
| `engine/` `C:\vt-eng` | exit 0 |
| `engine-amd/` `C:\vt-amd` | exit 0 |

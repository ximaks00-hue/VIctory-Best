# AMD quick-find cache keeps `any` in the key

Worktree `d:\GTA 6 inD3X\vt-amd-quickfind`, branch `feat/amd-quickfind-any`, base `engine-amd` `5983166`.

## Bug

NVIDIA's lookup cache (`engine` `shadow.rs`, `LOOKUP_CACHE`) remembers an ask as `(address, len, any)`. `find` is `any = false`. `find_any` is `any = true`. Once windows are finer than one 4 MiB cell, those two asks of the same range can name different windows.

AMD `VICTORY_QUICK_FIND` stored `(address, len, changed, weak)` and hashed `address ^ len` only (`found_at` / `found` / `remember`). A hit for one kind was returned for the other. The gate itself was already right: the cache is off when `VICTORY_QUICK_FIND=0`, and on otherwise.

## Fix

`any` is part of the stored ask and of the slot. `found_at` still hashes `address ^ len`; the low bit of the slot is the kind, so `find` and `find_any` of one range do not share a slot. `found` still checks the whole ask, including `any`, so a neighbor collision cannot hand back the other window. `lookup` passes `any` into both helpers. The table stays the direct-mapped `FOUND` vector. It is not NVIDIA's `HashMap`.

## Check

```text
CARGO_TARGET_DIR=C:\vt-amd
cargo check -p victory-gpu
```

Unit tests in `shadow.rs`: `find_and_find_any_do_not_share_a_slot`, `find_and_find_any_do_not_share_a_cached_answer`.

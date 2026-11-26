# Heap-worker show-after (AMD engine)

`VICTORY_SHOW_AFTER=1` held a neutral stand-in on the list path, then wrote the real SRV from `texture_slots_flip` after that submission finished. The heap worker did not. `heap_worker::take_ready` called `HostHeap::publish`, and publish mirrored the real descriptor while the upload list was only about to be submitted. Shaders could sample the texture before the copy landed.

The stand-in itself is the avatarmanz/VIctory-7900XTX queue, which codec-d/cool_fox carries too. NVIDIA Best stamps worker publishes as a per-thread show-wave so they wait for the submission that runs their lists. This port is that wave, on the AMD tree.

Worktree `d:\GTA 6 inD3X\vt-amd-show-worker`, branch `feat/amd-show-after-worker`, base `engine-amd` `main` `5983166`. Commit `bd60cac`.

## What moved

- `descriptor/host.rs`: `SHOW_WAVE` plus `begin_show_wave` / `stamp_show_wave`. A worker `publish` under `VICTORY_SHOW_AFTER` calls the existing `show_later` stand-in and queues a flip at `after == u64::MAX` with that wave. `stamp_show_wave` writes the submission number. `texture_slots_flip` and `bake_flips_in_flight` leave `u64::MAX` alone, matching NVIDIA Best.
- `heap_worker.rs`: `take_ready` calls `begin_show_wave` when the switch is on and this take actually has lists. An empty re-entry does not open a new wave.
- `host.rs`: after `STARTED` advances, `stamp_show_wave` names that submission. AMD `execute_parts` can cut one taken batch in two, so the wave stays open until that call returns and a later piece moves the wait onto its own submission. The real SRV still appears only after the upload's submission has finished.

`VICTORY_SHOW_AFTER` unset is the old mirror-at-once publish. Bake uploads still use `take_ready_for_bake` and `publish_uploaded_slot`.

## Check

```text
CARGO_TARGET_DIR=C:\vt-amd cargo check -p victory-gpu
```

Finished `dev` profile successfully (2026-11-26). No game run.

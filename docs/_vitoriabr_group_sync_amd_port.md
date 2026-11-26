# VItoriaBr GROUP_SYNC auto on AMD (rank 6)

Surgical port of NVIDIA `barrier_mode` / `parse_group_sync` onto engine-amd. No game crates. GPL-3.0-or-later, same terms as both trees.

- **Worktree:** `d:\GTA 6 inD3X\vt-amd-group-sync`
- **Branch:** `feat/vitoriabr-group-sync-amd`
- **Base:** engine-amd `cf8d584` (`gpu: bind aligned constant views on the host copy`)
- **Commit:** `f46c7cf42f6edca937c7c66a31fbb591dc74ba26`
- **Source:** `VIctory-Best/engine` `emit/lower.rs` `barrier_mode` and `emit/mod.rs` `parse_group_sync` (NVIDIA `2e9012f` lineage, already matching VItoriaBr `barrier_mode`). Gap audit donor tag: VItoriaBr `1361e19`.

## Landed

- `crates/victory-shader/src/emit/mod.rs` — `parse_group_sync`. Unset, `auto`, empty, or any value other than `0`/`1`/`2` is mode `3`. `0`, `1`, and `2` keep their previous meanings. The shader cache and `translation_fingerprint` already key on `group_sync()`, so the default byte changes from `2` to `3` and busts cached translations. On a wave64 host the emitted title barriers match the old always-wait default; the key still changes.
- `crates/victory-shader/src/emit/lower.rs` — `barrier_mode` for the title's `s_barrier`. The shared-memory fence (bit 8) stays. The UAV fence (bit 2) stays when the program writes UAVs. Automatic mode drops `SYNC_THREAD_GROUP` (bit 0) only when all of these hold: host wave is known and narrower than the console wave, the group is one console wave (`threads` product `<=` console wave), and the barrier sits in a `fence_only` block. Translation-added LDS meetings still go through `meeting_mode` and still wait unless the switch is `0`.
- Unit tests, both green: `automatic_barriers_keep_fences_and_only_drop_unsafe_sync`, `group_sync_defaults_to_auto_and_keeps_explicit_overrides`.

## AMD wave64 and `needs_every_lane`

`barrier_mode` reads `host_max_wave()` and `self.wave()` (`native.wave64` → 64, else 32). The portable test's `(64, 64, …, divergent=true)` case keeps the wait. An AMD host whose widest wave is 64 therefore keeps every title group wait, including barriers in blocks some lanes skip.

`needs_every_lane` (the `"… where not every lane runs"` refusals and `MASK_ELSEWHERE`), `widen`, `split_lds`, and `take_needs` are unchanged. Those paths exist so two host waves of a console wave64 program can meet. The meetings they insert still use `meeting_mode` (group wait plus LDS fence, fence alone only for `VICTORY_GROUP_SYNC=0`). Automatic mode does not clear that wait and does not make a `needs_every_lane` refusal succeed.

The narrow-wave drop applies when `host_max_wave()` is 32 and the console program is wave64: one console wave is two host waves, and a divergent title `s_barrier` in a single-wave group would wait for a host wave that never arrives. Multi-wave groups (`threads` product above the console wave, or an unknown thread count) keep the wait, so cross-wave synchronization stays. Unknown host wave (`0`, before `set_host_max_wave`) keeps the wait.

`VICTORY_GROUP_SYNC=2` is the previous always-wait default.

## Skipped

- VItoriaBr `TEST_GROUP_SYNC` thread-local override. The new tests call `barrier_mode` / `parse_group_sync` directly. AMD `wave64_tests` do not set that override.
- Game, GPU submission, and `needs_every_lane` / `widen` control flow. No change there.
- Older memory-only `s_barrier` CFG walks. Superseded by `fence_only` plus this switch, same as the NVIDIA stability port.

## Verification

```text
cargo test -p victory-shader --lib automatic_barriers_keep_fences_and_only_drop_unsafe_sync
cargo test -p victory-shader --lib group_sync_defaults_to_auto_and_keeps_explicit_overrides
cargo check -p victory-shader
```

All three finished with exit code 0 in `vt-amd-group-sync` (1 passed each; `cargo check` `Finished dev`).

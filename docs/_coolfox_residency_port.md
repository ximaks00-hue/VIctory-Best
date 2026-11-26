# cool_fox residency port (NVIDIA engine)

Rank 4 from `analysis/cool_fox.md`: host-memory admission for texture prefetch and upload storage. GPL-3.0-or-later, same terms as both trees. Credited to codec-d/cool_fox. No game files. No bake-upload path and no d16 table strides.

Source: `d:\GTA 6 inD3X\cool_fox` HEAD `f4b48ad` (`crates/victory-gpu/src/residency.rs` and the pool / texture / ahead / draw admission call sites). The DoubleGhosty mirror is a single-commit snapshot ([DoubleGhosty/cool_fox](https://github.com/DoubleGhosty/cool_fox.git)). The budgets themselves are the values from codec-d commits `641835a4`, `fabb872a`, `c64fc9b4`, `08e4574d`, and `e94d277a`.

cool_fox runs this module on every launch. The NVIDIA port follows `engine-amd/crates/victory-gpu/src/residency.rs`: the budgets stay off unless `VICTORY_RESIDENCY=1`.

Worktree `d:\GTA 6 inD3X\vt-coolfox-residency`, branch `feat/coolfox-residency`, off engine `main` `6726fb8`.

## Commit

| Tree | Branch | Base | Commit |
| --- | --- | --- | --- |
| `engine` | `feat/coolfox-residency` | `6726fb8` gpu/shader: keep Wave32 join guards and free descriptor slots | `db08e7d62546293311e1b75b53dea6f5dca1e143` |

`cargo check -p victory-gpu` with `CARGO_TARGET_DIR=C:\vt-eng` finished clean (`dev` profile).

## Switch

`VICTORY_RESIDENCY=1` turns the budgets on. Unset or any other value leaves them off.

`scripts/play-best.ps1 -Vendor nvidia -Residency` sets `VICTORY_RESIDENCY=1` (the AMD `-Residency` block already did). Also `VICTORY_RESIDENCY_LIMITED=1` forces the 32 GiB-host caps on a larger machine.

The only default-path change, matching engine-amd, is a 500 ms pause of the bindless texture pass after `E_OUTOFMEMORY` on a host texture or upload buffer (`upload_refused`). Commit floors, prefetch caps, and spare trimming do not run while the switch is off.

When the switch is on:

- Sample physical RAM and commit once a second (`Host::sweep`). Enter pressure at or below 3 GiB free RAM or 4 GiB commit; leave only above 5 GiB and 6 GiB.
- Prefetch ceiling 64 MiB/frame under pressure, or on a machine with 32 GiB of RAM or less once staging exceeds 1 GiB. 16 MiB when commit is under 1.5 GiB or an allocation just failed.
- Stop the bindless texture pass below 512 MiB of commit (256 MiB for a bake-source pass).
- Refuse a brand-new staging upload buffer below 1 GiB of commit. Reusing a spare buffer stays open.
- On a machine with 32 GiB of RAM or less, the default `VICTORY_TEXTURE_STAGE_MB` budget (192) is capped at 128 MiB before catch-up. An explicit `VICTORY_TEXTURE_STAGE_MB` is left alone, and so is a bake-source pass.
- Idle scratch chunks are dropped while pressured, and not kept while commit is critical. Idle pooled staging is dropped the same way (none while critical, at most 8 MiB while pressured).
- Idle timeout for system-RAM caches uses the smaller of free RAM and free commit.

A refused staging buffer does not mark the descriptor slot served, so the queue retries it on a later frame.

## Landed

| File | Hook |
| --- | --- |
| `crates/victory-gpu/src/residency.rs` | Gated module, including the three unit tests from codec-d/cool_fox |
| `lib.rs` | `mod residency` |
| `host.rs` | `coarse_ms`, `refresh` in the once-a-second sweep, scratch trim, upload-buffer `E_OUTOFMEMORY`, `ram_idle_ms` headroom |
| `texture.rs` | `live_staging_bytes`, new-buffer growth gate, spare reclaim |
| `draw.rs` | `heap_textures`: 128 MiB cap, `prefetch_limit`, `admit_texture_pass`, deferred-slot retry |
| `resource.rs` | `allocation_error` when a host texture cannot be created |
| `shadow.rs` | `live_span_bytes` for the pressure log (bytes of live buffer mirrors) |

## Gaps

The NVIDIA tree does not have cool_fox `pool.rs` or `texture/ahead.rs`. Those files were not added.

- **No texture-block pool.** NVIDIA staging is one upload buffer per texture (`texture::staging_buffer`), not 64 MiB slices from `pool::staging`. The growth gate therefore applies to every new staging buffer while the switch is on, not only to speculative bindless picks (`PICKING && !BAKING` in cool_fox / engine-amd). Spare-pool reuse is still allowed.
- **No ahead-of-submit queue.** cool_fox `texture/ahead.rs` caps bytes already in flight (32 MiB on a limited host) and refuses new ahead jobs when growth is closed. That path does not exist here.
- **No `bury_lag`.** engine-amd lowers the default recycle delay to 16 submissions on a limited host. This engine has no bury lag.
- **No `VICTORY_KEEP_FREED` five-minute idle.** `ram_idle_ms` still uses 10 s / 5 s / 2 s. With the switch on, the input is `min(free RAM, free commit)` instead of free RAM alone.
- **Admission is the bindless heap pass.** Table-sampled uploads that never go through `State::heap_textures` are not stopped by `admit_texture_pass`. They still hit the new-buffer gate inside `staging_buffer` when the switch is on.
- **Not in this task.** Bake upload (`BAKE_UPLOAD`, `execute_sync_internal`, `flush_for_bake`) and d16 `SLOT_TABLE_STRIDES`. Descriptor `release_tables` and the Wave32 join guard are the earlier stability port (`docs/_coolfox_stability_port.md`).

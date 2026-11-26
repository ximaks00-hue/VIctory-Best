# Card `no_room` retry (upstream VIctory #3198)

Surgical port from `d:\GTA 6 inD3X\victory-fork` `crates/victory-gpu/src/resource.rs` (Wave B #11) into both Best engines. No commit/push.

`CreateCommittedResource` returning `E_OUTOFMEMORY` used to set `Hosted.refused`, so the texture was never asked again and stayed black. A card that is only full for a moment now records `Hosted.no_room` and is asked again after `NO_ROOM_AGAIN_MS` (1000). Any other failure stays `refused`.

## Landed (both `engine/` and `engine-amd/`)

- `Hosted.no_room: AtomicU64` (`0` = never). `moment()` / `long_ago` were already in both `host.rs`; no helper change. The wait is `long_ago(no_room, NO_ROOM_AGAIN_MS, 0)`.
- `NoTexture::{Refused, ForNow}`, `no_texture(HRESULT)`, counters `NOT_MADE_FOR_NOW` and `MADE_AFTER_NO_ROOM`.
- `hosted`: while the wait has not elapsed, return without calling the driver. `ForNow` stores `moment().max(1)` and counts. Success clears `no_room` and counts `MADE_AFTER_NO_ROOM` when a wait had been set.
- `host_texture` / `host_texture_as` return `Result<ID3D12Resource, NoTexture>`. `E_OUTOFMEMORY` and a missing host are `ForNow`. Other HRESULTs (including device removed) are `Refused`. Out-of-room warnings are the first and then every power-of-two-th.
- `host_waits` is unchanged: a `ForNow` texture is not refused and still has no host copy, so descriptor slots keep waiting.
- Tests: `only_a_card_without_room_is_asked_again`, `a_texture_without_room_is_made_on_a_later_use`.
- Memory line: when `NOT_MADE_FOR_NOW > 0`, `copystat.rs` logs how many asks found no room and how many were made on a later use. That module is `feature = "diagnostics"` in Best (fork compiles it always).

## Kept from Best

- NVIDIA and AMD `streamed_mip_levels` (fork inlines the tile shape check). Placed, tiles, and the AMD held-level path (`from_level`, `wanted`, `grown`, prefill, `HELD`) are unchanged.
- A reserved create that fails is still `.ok()`'d, then the committed create runs. The wait is decided by that committed result, as in the fork.
- `crate::residency::allocation_error` still runs on a create failure, so an `E_OUTOFMEMORY` also arms the existing upload pause. Fork has no such call.

## AMD-only

- The texture-pool early return stays a success (`Ok`). It is not a `no_room` wait.
- `CreateCommittedResource` still uses `not_resident()`, then `resident` + `mapped`. That second failure used to drop the texture and refuse it for the run. It now uses the same split: `E_OUTOFMEMORY` is `ForNow`, anything else is `Refused`, and `allocation_error` runs there too.

## Verify

```text
cargo check -p victory-gpu --message-format=short
```

| Tree | Target dir | Result |
|---|---|---|
| `engine/` | `C:\vt-eng` | exit 0 |
| `engine/` `--features diagnostics` | `C:\vt-eng` | exit 0 (unrelated `host.rs` `blocked` warning) |
| `engine-amd/` | `C:\vt-amd` | exit 0 |
| `engine-amd/` `--features diagnostics` | `C:\vt-amd` | exit 0 |

`cargo test -p victory-gpu --lib -- without_room -- --test-threads=1`: both tests passed in each tree (NVIDIA 1.28s, AMD 1.35s, including the GPU retry). AMD lib-test build warned that `State::tables` is unused; that warning is outside this port.

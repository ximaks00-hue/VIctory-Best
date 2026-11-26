# victory-amd SYNC_SKIP (both engines)

Surgical GPL-3.0-or-later port from **myokex/victory-amd** (`vi-fx3`, `descriptor/host.rs` + `descriptor.rs` `sync_heaps` / `sync_line`). Opt-in only. Uncommitted. Did **not** touch `CLAMP_BATCH` / `PAGE_LIST` / ASYNC pin / play-best defaults.

## Switch

| Var | Default | Effect |
|---|---|---|
| `VICTORY_SYNC_SKIP` | off | `=1`: keep per-heap page copies + slot hold state; skip whole unchanged pages and settled/deferred records during `sync_heaps`; revisit pages whose table stamps may have lapsed |

## Landed

### `descriptor/host.rs` (both)

- `sync_skip()`, `SkipState` / `KeptPage`, `SKIP_COUNTS` / `SKIP_KEPT`
- `skip_begin`, `mirror_copied_page_skip`, `skip_revisits`, `forget_copied`
- Frame-line meters when the switch is on

### `descriptor.rs` (both)

- `sync_heaps` branches on `host::sync_skip()`
- `sync_line` emits skip stats when enabled

## Best adaptations

| Item | NVIDIA (`engine/`) | AMD (`engine-amd/`) |
|---|---|---|
| Last-seen store | `copied: Mutex<Vec<u64>>` fingerprints (donor-like) | `copied: Mutex<Vec<u8>>` raw records; skip compares bytes |
| Mirror dues | `HostHeap::mirror` (HEAP_FAST `made_already` intact) | same + AMD wait/`shows_none` filters → `copied_wait` |
| Table deferral | `tabled_lately` / `TABLED_FRAMES` | `copied_tabled` / `COPIED_FRAMES` for stamps |
| Parallel sync | N/A (single-thread + `SYNCING`) | skip forces **sequential** page walk; parallel `Copied::changes` path unchanged when off |
| Donor `table_buffers` | omitted (not in Best) | omitted |
| Type name | `Due` | `SkipDue` (Best already had texture-queue `Due`) |
| HEAP_FAST | untouched (`made_already` / `mirror_for_pass`) | untouched |

## Intentional gaps

| Item | Why |
|---|---|
| Donor unit tests (`sync_skip_tests`) | Not ported this slice |
| Donor `mirror_record_in` / fingerprint print on dues | Best mirrors via `mirror`; AMD stores bytes not prints |
| AMD skip + port-descriptor “check” pages | Skip walk still reads marked ranges; no separate miss accounting |
| `play-best.ps1` default | Stays off (opt-in) |

## Verify

```text
cargo check -p victory-gpu   # engine/     — OK
cargo check -p victory-gpu   # engine-amd/ — OK
```

## Donor mapping

| Donor | Best |
|---|---|
| `host::sync_skip` / `SkipState` | both engines |
| `mirror_copied_page_skip` + revisits | both; AMD sequential when on |
| `SKIP_COUNTS` frame line | both `sync_line` |

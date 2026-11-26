# Descriptor hot-path probe (`view` / `tagged_record`)

Closes STATUS “Descriptor hot-path probe”. Uncommitted in this slice.

## Problem

`record_key` already read title slots through `host::read_into` (kernel / plaincopy). Hot-path helpers still used raw `read_unaligned` on the guest VA:

- `descriptor::view` / `view_and_key`
- `descriptor::tagged_record` (`rtv_record` / `dsv_record`)
- `descriptor::record_at`

Unmapped title pages → process fault.

## Fix (both engines)

Shared probe helpers in `descriptor.rs`:

| Helper | Role |
|---|---|
| `title_slot_bytes::<N>` | `read_into` into `[u8; N]` |
| `title_view_words` | 12-byte view record → `[u32; 3]` |

Wired into `view`, `view_and_key`, `tagged_record`, `record_at`.  
`host::record_key` now calls `title_view_words` (one path).

## Verify

```text
cargo check -p victory-gpu   # engine/ + engine-amd/
```

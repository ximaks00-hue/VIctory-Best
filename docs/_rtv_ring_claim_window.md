# RTV/DSV ring per-submission claim window

Best-local fix for `TODO(rtv-ring)` in both `host.rs` trees. Uncommitted in this slice.

## Problem

`publish_view_ring` used `mark.swap(next)` and stamped the contiguous `[mark, next)` range with the submitting fence. Concurrent `claim_view_slot` on other recording threads advanced `next_*` into that range, so one publish could:

- stamp **foreign** slots with this fence, or
- steal slots from a peer publish

→ wrong fence on a slot → rewrite while another submission’s GPU still uses the view.

## Fix

Per-list **claim window**:

| Piece | Role |
|---|---|
| `HostList::rtv_slots` / `dsv_slots` | Slots claimed while recording this list |
| `Host::loose_rtv` / `loose_dsv` | Claims without a list (presenter, tests, helpers) |
| `Host::rtv(list, …)` / `dsv(list, …)` | Claim + push into list or loose |
| `publish_view_ring(value, lists)` | Stamp **only** those lists’ slots (+ drain loose) |

Removed `rtv_mark` / `dsv_mark` cursor model.

## Call sites

- Recording on a list → `Some(list)` (draw / list clear / …)
- Host-only → `None` (presenter overlay, resource depth helper, pipeline tests)

## Verify

```text
cargo check -p victory-gpu   # engine/ + engine-amd/
```

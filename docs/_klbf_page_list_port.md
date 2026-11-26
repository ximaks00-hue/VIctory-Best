# klbf-lab `VICTORY_PAGE_LIST` (both engines)

Surgical port of PastiiJay/klbf-lab page-list resolve timing. GPL-3.0-or-later. Credit: **PastiiJay/klbf-lab** (analysis JappertjeV, #3). No game files. Default remains current Best Submit behavior.

## Problem

The title passes a pointer into a live page table: enqueue → map/fill pages → Submit → may reuse the table. When the HLE reads that list matters. klbf exposes `VICTORY_PAGE_LIST=enqueue|submit|late` for A/B.

## Landed

| Tree | Pieces |
|---|---|
| `engine/` + `engine-amd/` | `victory-hle` `dstorage.rs`: `PageList` / `page_list_when` / `VICTORY_PAGE_LIST` |
| NVIDIA | `Command::Read(Request, Option<Vec<usize>>)`; snap on `enqueue`; `late` skips hold of page-dest on self-submit |
| AMD | `Read.pages`; snap on `enqueue` via `list_of`; `late` does not block half-submit when `VICTORY_DSTORAGE_HALF=1` |

## Env

| Var | Default | Effect |
|---|---|---|
| `VICTORY_PAGE_LIST` | `submit` (unset) | Best's current path: list read when the worker runs, after title Submit gating |
| | `enqueue` | snap page numbers at enqueue; write uses the snap |
| | `late` | read when the worker runs; NVIDIA does not hold page-dest on half self-submit |

Safe / Play leave the knob unset.

## vs klbf

klbf freezes `PageRuns` (section holds) at submit. Best keeps lighter `Vec<usize>` snaps for `enqueue` only; default `submit` does **not** change resolve (still read-at-run after Submit hold / title Submit). Full `PageRuns` / `resolve_pages` not ported.

## Verify

- `cargo check -p victory-hle` in `engine/` and `engine-amd/`
- A/B: unset vs `enqueue` vs `late` on a load that maps page destinations

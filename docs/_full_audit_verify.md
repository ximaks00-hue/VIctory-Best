# Full audit verify — 2026-11-26

Recorded at start of pass; `main` unchanged except optional `feat/kelvaroq-0061-no-draw` branches.

| Field | NVIDIA | AMD |
| --- | --- | --- |
| Repo path | `VIctory-Best\engine` | `VIctory-Best\engine-amd` |
| `CARGO_TARGET_DIR` | `C:\vt-eng` | `C:\vt-amd` |
| **HEAD (main)** | `b05f845` — shader: a root constant's first dword is an offset | `b10d721` — gpu(amd): align indirect budget tests with take-nothing |

## Pass / fail matrix

| Step | NVIDIA | AMD | Notes |
| --- | :---: | :---: | --- |
| `cargo check -p victory-gpu -p victory-shader -p victory-hle --locked` | **PASS** | **PASS** | ~10.4s / ~12.9s |
| `cargo test -p victory-shader --lib --offline` | **PASS** | **PASS** | 229 passed, 3 ignored / 309 passed, 4 ignored (~422s AMD) |
| `cargo test -p victory-gpu --lib --offline` | **PASS** | **PASS** | 241 passed, 7 ignored / 391 passed, 35 ignored (~10s AMD) |
| kelvaroq `0061-no-draw` port | **PASS** | **PASS** | feat branches; not merged to `main` |
| Compile breaks introduced | **none** | **none** | |

### AMD indirect

Indirect-related lib tests reported **pass** on `engine-amd` `b10d721`, including e.g. `warp_a_record_that_does_not_fit_may_take_nothing`, `warp_budget_saturates_without_wraparound_and_preserves_draw_fields`, `warp_window_leaves_unfilled_slots_empty_and_uncharged`.

## Optional port: kelvaroq 0061

| | NVIDIA | AMD |
| --- | --- | --- |
| Branch | `feat/kelvaroq-0061-no-draw` | `feat/kelvaroq-0061-no-draw` |
| Worktree | `d:\GTA 6 inD3X\vt-k61-eng` | `engine-amd` worktree (same branch name) |
| Commit | `77d8bd6` | `38a14b1` |
| `cargo check -p victory-gpu --offline` | **PASS** | **PASS** |

Details: [`_kelvaroq_0061_port.md`](_kelvaroq_0061_port.md).

## Commits this pass

| Repo | Branch | SHA | Message |
| --- | --- | --- | --- |
| `engine` | `feat/kelvaroq-0061-no-draw` | `77d8bd6` | gpu: optional VICTORY_NO_DRAWS CPU ceiling diagnostic (kelvaroq 0061) |
| `engine-amd` | `feat/kelvaroq-0061-no-draw` | `38a14b1` | gpu(amd): optional VICTORY_NO_DRAWS CPU ceiling diagnostic (kelvaroq 0061) |

`main` on both repos: **no new commits** (verify-only on `main`; 0061 on feature branches only).
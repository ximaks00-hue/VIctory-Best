# Kelvaroq 0061 no-draw (NVIDIA + AMD)

Surgical port of fablinoo/kelvaroq patch `0061-no-draw` (`kelvaroq/native/patches/0061-no-draw.patch`). GPL-3.0-or-later, same terms as both trees. Credit: **kelvaroq**. No game files.

## Landed

| Tree | Worktree / branch | Parent | Commit |
| --- | --- | --- | --- |
| NVIDIA `engine` | `d:\GTA 6 inD3X\vt-k61-eng`, `feat/kelvaroq-0061-no-draw` | `b05f845` | `77d8bd6` (`git log -1` on branch) |
| AMD `engine-amd` | same repo `main` worktree, `feat/kelvaroq-0061-no-draw` | `b10d721` | `38a14b1` |

- `crates/victory-gpu/src/pipeline.rs`: `no_draws()` reads `VICTORY_NO_DRAWS=1` once; warns on enable.
- `host_pipeline`: returns `None` when `no_draws()` (drops draws/dispatches without translation).
- `hand_out`: skips `make::early` when `no_draws()` so pipelines are not translated at creation.

Default: **off** (unset or not `1`). Diagnostics only; black frame + CPU-bound frame time when on.

AMD mirror is the same logic; `hand_out` still calls `known::note` before the gated `make::early`.

## NVIDIA-only note

NVIDIA also has `host_pipeline_for` (format-mismatch remakes). Kelvaroq's patch did not gate it. With `VICTORY_NO_DRAWS=1`, ordinary draws drop via `host_pipeline`; a format-remake path could still translate until a follow-up gates `host_pipeline_for`.

## Compile / test (port)

`CARGO_TARGET_DIR=C:\vt-eng` / `C:\vt-amd`:

- `cargo check -p victory-gpu --offline` on both port branches — finished clean
- Full verify pass used pre-port `main` heads for lib tests (see `_full_audit_verify.md`)

No game run.
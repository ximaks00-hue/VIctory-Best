# Marvisak GPU fixes (rank 7)

Surgical port of gap-audit rank 7 from Marvisak-VIctory `63bcca4` (GPL-3.0-or-later, same terms as both trees). No game files.

**Credit:** Marvisak-VIctory (`d:\GTA 6 inD3X\Marvisak-VIctory`).

| Donor | Issue | What it fixes |
| --- | --- | --- |
| `6fcbbe9` | #2301 | Shader bytecode in a pipeline stream is read with `read_unaligned` |
| `78ed12e` | #2449 | A null `CreateConstantBufferView` description writes `Constant(0, 0)` |
| `ea488a9` | #2462 | A typed UAV in a format the host cannot store is not created |

Bases: NVIDIA `engine` `de415f5`; AMD `engine-amd` `ee8e49f`. Worktrees: `d:\GTA 6 inD3X\vt-marv-gpu-eng`, `d:\GTA 6 inD3X\vt-marv-gpu-amd`, branch `feat/marvisak-gpu-fixes` on each repo.

Best does not have the donor's `read_stream` helper or castable-format list. Each fix is the same behaviour on the functions Best already has (`create_stream`, `create_cbv`, `fits`).

## Landed

### NVIDIA (`engine`)

| Commit | Donor | Change |
| --- | --- | --- |
| `bd85bdfbc79e9d4fab2a93f7835731fd43da8331` | `6fcbbe9` (#2301) | `pipeline.rs`: bytecode at stream `+8` is `read_unaligned`. Test `a_stream_of_any_alignment_is_read` builds a 1-byte-off stream and reads it through `create_stream`. |
| `6fe2051882223b3848329bf3267a374d44ac63d5` | `78ed12e` (#2449) | `descriptor.rs`: null `create_cbv` records `View::Constant(0, 0)` instead of leaving the previous view. Test `null_cbv_clears_a_stale_view`. |
| `ac2ba2b43fb2c0d788f2b544ed2a3d199f46aa97` | `ea488a9` (#2462) | `descriptor/host.rs`: `typed_store` asks the device (`TYPED_UNORDERED_ACCESS_VIEW`). `fits` refuses an unordered view when the format it is made in cannot be stored. A typed texture (and a stand-in target) is checked as its own format; a typeless texture is checked as the format the view names. A null description of a typeless texture is unchanged. |

### AMD (`engine-amd`)

| Commit | Donor | Change |
| --- | --- | --- |
| `4ce6b16bd84a0a144d3938cc1298445ed6c4dbe0` | `6fcbbe9` (#2301) | Same bytecode read as NVIDIA. |
| `681ea1c7d3d1da01849dd18d43e71f4133d58fc6` | `78ed12e` (#2449) | Same null CBV clear as NVIDIA. |
| `d3017e8fccafde9ffc652f79a804067b923b38e4` | `ea488a9` (#2462) | Same typed-UAV guard as NVIDIA. |

## Skipped

Nothing skipped.

#2462 is not an NVIDIA-only patch. The donor queries `CheckFeatureSupport` and refuses the view on any host that lacks typed UAV support for that format. The device-removal report names NVIDIA Windows 10 and `B5G5R5A1_UNORM`. AMD `fits` had the same hole (a view in the texture's own format was created without that query), so the same guard landed there. On a card that stores to the format, `typed_store` is true and the view is still made.

## Test

`CARGO_TARGET_DIR=C:\vt-eng` / `C:\vt-amd`, from each worktree:

```text
cargo check -p victory-gpu --locked
cargo test -p victory-gpu --lib --locked -- a_stream_of_any_alignment_is_read
cargo test -p victory-gpu --lib --locked -- null_cbv_clears_a_stale_view
```

Both trees: `cargo check` finished. Both tests passed (1 passed each). #2462 has no unit test in the donor commit; the guard compiles inside `descriptor/host.rs` (Windows host views).

No game run.

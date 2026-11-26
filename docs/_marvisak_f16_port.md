# Marvisak f16 inline constants (both engines)

Surgical port of gap-audit rank 5 from Marvisak-VIctory `f3578e3` (*Shaders: decode f16 inline float constants in whole-wave v_add_f16 simulation*, #2493). GPL-3.0-or-later, same terms as both trees. No game files.

**Credit:** Marvisak-VIctory (`d:\GTA 6 inD3X\Marvisak-VIctory`), `crates/victory-shader/src/emit/wave.rs`.

Bases: NVIDIA `engine` `a9a056c`; AMD `engine-amd` `3a56fe3`. Both were on `main` at those SHAs when branched. Neither tree already decoded `v_add_f16` inline codes `240..=248` as fp16 halves; both sent every `Operand::Const` in the lane simulator through `resource::inline`.

## Landed

Worktrees: `d:\GTA 6 inD3X\vt-f16-eng`, `d:\GTA 6 inD3X\vt-f16-amd`, branch `feat/marvisak-f16-inline`.

| Tree | Branch | Base | Commit |
| --- | --- | --- | --- |
| `engine` (NVIDIA) | `feat/marvisak-f16-inline` | `a9a056c` | `de415f5` |
| `engine-amd` | `feat/marvisak-f16-inline` | `3a56fe3` | `467708b` |

### This port adds

In `simulate`'s lane fetch, `v_add_f16` maps inline codes `240..=248` to fp16 halves:

`0x3800, 0xB800, 0x3C00, 0xBC00, 0x4000, 0xC000, 0x4400, 0xC400, 0x3118`

(0.5, -0.5, 1.0, -1.0, 2.0, -2.0, 4.0, -4.0, 1/(2*pi)). Other opcodes still use `resource::inline` (f32 bits). The f32 encodings of +/-0.5, +/-1, +/-2 and +/-4 have a zero low half, which is the zero-identity bug on the donor.

`Op::AddH` identity on both Best trees stays a full-register zero (`k == 0`). Those f32 patterns are already not zero under that check, so the recognized whole-wave sum shape for these constants was already absent. The port stores the fp16 half in `Sym::K` before that check.

The donor test `v_add_f16_inline_float_constants_are_not_zero_identity` is ported in `emit/wave.rs`. Best reports a whole-wave f16 sum as `Shape::Active(Op::AddH, src, mask, 0)`. The donor asserts `Shape::Half(..., 31)`; this simulator has no half-tracking symbol. Inline 0 (code 128) still follows the wave32 DPP / `v_permlanex16` tree. Codes `240..=248` do not.

## Test

`CARGO_TARGET_DIR=C:\vt-eng` / `C:\vt-amd`, from each worktree:

```text
cargo test -p victory-shader --lib v_add_f16_inline_float_constants_are_not_zero_identity
```

Both: `emit::wave::tests::v_add_f16_inline_float_constants_are_not_zero_identity` ok (1 passed).

No game run.

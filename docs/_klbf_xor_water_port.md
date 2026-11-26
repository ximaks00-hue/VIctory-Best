# klbf beta XOR water — both engines

**Ported.** No commit, no push. Donor PastiiJay/klbf-lab `ee7081b` (*Textures: the pipe and bank XOR swizzle modes are addressed…*) on `origin/beta` (`6cce57e`). GPL-3.0-or-later.

Credit chain: MiamiGame/XTP `00c60fb` + `188d895`; Mesa addrlib `gfx10SwizzlePattern.h` (MIT); integrated by klbf-lab. TEXTURE_BACK kinds (vx-layer / Neptune) were already in Best — not re-ported.

## Problem

Ocean height maps (256×256 `R32_FLOAT` and kin) live in pipe/bank XOR swizzle (`_X` / `_T`). Best had no address pattern for those modes, so `Layout::tile` failed on copy-back (`Unsupported`) and the CPU physics read empty height → boats on the seabed.

## Landed

| Piece | Where |
|---|---|
| `texture/patterns.rs` + `generate.rs` | both `victory-formats` — RB+ patterns; Series X (32 pipes / 8 packers) and Series S (8 / 4) |
| `Pipes`, `Layout::for_gpu` / `Texture::for_gpu` | both `texture.rs` — XOR single-sample modes addressable |
| `Console::pipes()` | both `console.rs` |
| Title / XG layouts | both `resource::texture_layout`, `hle/xg` → `for_gpu(..., pipes(), 0)` |
| Texback log `swizzle` | both `texback.rs` |
| Uploads still skip XOR | unchanged |

## `VICTORY_TEXTURE_BACK_MODES`

Neptune had unset → `"0"` (linear only) because tiling XOR without patterns painted foam / black patches.

After XOR patterns:

| Env | Effect |
|---|---|
| **unset** | every **addressable** mode (incl. XOR) — water height copy-back works |
| set (incl. `0`) | only listed mode numbers |

## Not ported

- `VICTORY_FRAMEGEN`, `VICTORY_TEXTURE_MAX_DIM`, resumable prebuild
- Re-port of TEXTURE_BACK kinds (`ebdbcc3`)

## Verify

```text
cargo check -p victory-formats -p victory-gpu   # each tree
cargo test -p victory-formats --lib -- texture::
```

NVIDIA: 17 passed, 2 ignored. AMD: 23 passed, 2 ignored (incl. `hand_checked_xor_addresses`, `xor_addresses_follow_addrlib`, `series_x_and_series_s_differ_for_64kb_r_x`).

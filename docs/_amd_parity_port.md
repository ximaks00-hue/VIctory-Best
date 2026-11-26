# AMD parity slice — integer d16 table strides

**Ported.** Commit `3d8f3fe889d1ba0a68c1cf78eef1091d93eed223` on `feat/amd-parity-slice` (`d:\GTA 6 inD3X\vt-amd-parity`), parent engine-amd `3a56fe3`.

`cargo check -p victory-shader -p victory-gpu` with `CARGO_TARGET_DIR=C:\vt-amd` finished clean.

## Choice

1. **d16 `SLOT_TABLE_STRIDES` — taken, gated.** The AMD lowering already zero- and sign-extends integer `buffer_*_format_d16_*` when `integer_view` sees a bindless `ResourceHeap` slot. Descriptor tables (`RootType::Table`) were the remaining shortcut: `slot_word` returned nothing, so facial and wrapped-mesh shaders widened those halves as float16. The emit path can take the NVIDIA/cool_fox split (table shaders bind the same stride/kind words without the bindless heap sweep). On this tree those table entries are copied into **dynamic** slots (`make_at` / `make_listed`), which did not publish a stride word; title-heap slots already store `stride | VIEW_INTEGER`.
2. **`VICTORY_BAKE_UPLOAD` — not this slice.** `VICTORY_SHOW_AFTER` is already on AMD, so the bake list would be the next port. d16 is the higher-value fix: it corrects shader bits, and the bake path is a second command-list policy on top of show-after.
3. **rebar_copy 0039 — not this slice.** Still absent on AMD. It does not fix the integer-d16 table reads.

## What landed

| Piece | Behavior |
| --- | --- |
| `SLOT_TABLE_STRIDES` | Root SRV `t251`. cool_fox `f4b48ad` uses `t252`. NVIDIA Best `17017cd` uses `t251` because `t252` is its view-address SRV. AMD keeps view addresses inside the strides buffer and uses `t253` for `SLOT_FAULTS`, so `t251` matches NVIDIA. |
| Emit | `integer_view` may read a table slot only while the switch is on. The byte-stride multiply stays bindless-only, so a table shader does not request `SLOT_STRIDES` or the heap sweep. |
| Bind | `heap_strides` sets the root SRV and keeps the buffer (`first_use` tag `gpu \| 2`, distinct from the sweep's `gpu \| 1`). No sweep. |
| Dynamic slots | While the switch is on, `make_at`, `make_listed`, null, raw, and constant dynamic slots write the packed word (raw views write `1` so a recycled slot drops a stale integer kind). |
| Root signature | `t251` stays a root descriptor, same as `SLOT_STRIDES` / `SLOT_MEMORY`, not a one-view table. |

## Gate and shader cache

`VICTORY_TABLE_STRIDES=1` (anything set and not `0`). **Unset is off.**

Unset:

- Table `d16` shaders do not gain a root SRV and do not change the integer select. Newly translated DXIL for those shaders matches the previous lowering.
- Dynamic stride words are not written, so the bindless `SLOT_STRIDES` table is unchanged.
- `shader_cache::build` does **not** append the switch. The default key is still `TRANSLATOR_VERSION` (1) plus the existing settings, so entries cached before this commit are still served. PORT, THIN, HOIST, and FSR keep those translations.
- `VICTORY_SHADER_KEY=source` does miss: the translator sources changed. That mode is already a per-build cache set.

Set:

- The cache key gains `VICTORY_TABLE_STRIDES=1`, so the whole set misses once and is translated again. Table `d16` shaders then request `t251` and keep UINT/SINT halves. Other shaders retranslate without that root SRV.
- Do not expect an old cache entry to pick up the fix. `TRANSLATOR_VERSION` was left at 1 on purpose; bumping it would drop every cached shader even with the switch off.

## Donors

- **codec-d/cool_fox `f4b48ad`** (GPL-3.0-or-later): table vs bindless stride root SRV, integer kind bits on `d16` loads and stores, dynamic-slot stride words.
- **VIctory-Best NVIDIA `17017cd`** (`engine` `a9a056c` history): `t251` binding, `heap_strides` without the sweep, root-signature “ours” slot. `BAKE_UPLOAD` (`a9a056c`) and kelvaroq rebar_copy `0039` (`71b652d`) were not ported.
- **kelvaroq `0038`** and **VIctory-7900XTX** were not the source of this slice. AMD already had the `0038` host-copy constant views and the bindless integer-kind table.

## Left alone

PORT (`VICTORY_PORT_CONSTANTS` / `VICTORY_PORT_DESCRIPTORS`), THIN list translation, HOIST indirect clamps, and the DexNom FSR bridge (`3a56fe3`) are not edited. With the switch unset they do not see a new root SRV, a new cache key, or new stride-table writes.

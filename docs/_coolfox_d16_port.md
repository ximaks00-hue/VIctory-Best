# cool_fox d16 table strides (NVIDIA engine)

Surgical port of analysis rank 3 from codec-d/cool_fox onto the NVIDIA engine. GPL-3.0-or-later, same terms as both trees. No game files.

Source: `d:\GTA 6 inD3X\cool_fox` HEAD `f4b48ad` (*Publish the pareto-residency Windows build and portable launcher*). The DoubleGhosty mirror is a single-commit snapshot of that tree. Upstream product is codec-d/cool_fox. The behavior is the facial-deformation and wrapped-mesh fix in `cool_fox/docs/bug-journal.md` (2026-11-25, 16:50–18:20): `buffer_load_format_d16_*` / `buffer_store_format_d16_*` on `UINT` and `SINT` views bound through descriptor tables.

Worktree `d:\GTA 6 inD3X\vt-coolfox-d16`, branch `feat/coolfox-d16-strides`, off engine `main` `6726fb8`.

## Commit

| Tree | Branch | Base | Commit |
| --- | --- | --- | --- |
| `engine` | `feat/coolfox-d16-strides` | `6726fb8` gpu/shader: keep Wave32 join guards and free descriptor slots | `55c783787c01a98b8b58ddf5d616aae50c6b73af` |

## Shader cache

**This busts the shader cache (`made>0`).**

Two DXIL changes miss entries built by `main`:

- Every bindless indexed buffer (`RootType::ResourceHeap`) now masks the stride word with `VIEW_STRIDE_BITS` before multiplying. The extra `and` is a different shader.
- `buffer_*_format_d16_*` on a descriptor table loads `t251` (`SLOT_TABLE_STRIDES`) and selects integer zero- or sign-extension when the view-kind bits are set. Those shaders also gain a root SRV.

A warm cache from before this commit reports `made>0` for those shaders and must be rebuilt before facial or wrapped-mesh draws are trusted. Non-`d16` typed loads (`buffer_load_format_x` and the rest) do not request `SLOT_TABLE_STRIDES` and keep their previous DXIL.

cool_fox’s journal says `made=0` against `tools/cache-pareto` after the integer branch was limited to `buffer_*_format_d16_*`. That cache was already produced by the same translator. This engine’s cache was not.

## Landed

### Root SRV `t251`

codec-d/cool_fox binds `SLOT_TABLE_STRIDES` as `t252`. This tree already uses 252 for `SLOT_VIEWS` (title addresses of buffer views, uiliannn/VItoriaBr). The table-strides root SRV is **`t251`**. It reads the same stride buffer as `t255` (`SLOT_STRIDES`). The separate register is what lets the host bind that buffer without the bindless heap sweep.

`VIEW_STRIDE_BITS` is the low 30 bits. `VIEW_INTEGER` is bit 31. `VIEW_SIGNED` is bit 30.

### `victory-shader` emit

`slot_word` loads the packed dword. `slot_stride` keeps the bindless byte multiply and masks the kind bits (`allow_table` false, so a table-only shader does not request `SLOT_STRIDES`). `integer_view` reads both kind bits for `ResourceHeap` and for `Table`.

The integer select runs only inside `buffer_*_format_d16_*` loads and stores. The typed handle stays the float one (`0x409`). The host word says whether the 16-bit channels are float bits or a zero- or sign-extended integer. That is the face-network path: halves live in `UINT` views, and a float widen turned them into noise.

### `victory-gpu`

`descriptor/host.rs` packs stride and kind into the stride table when a title slot is mirrored and when a dynamic slot is made (`make_at`, `raw_at`, `raw_uav_at`, and the null and constant clears). `SLOT_VIEWS` still stores the byte stride only.

`draw.rs` `heap_strides` binds `t251` and keeps the stride buffer alive. It does not run `heap_buffers`.

`pipeline/host.rs` leaves `t251` a root SRV. A bounded one-view table would not be the stride buffer.

## Not ported

- **`make_listed`.** cool_fox copies a cached descriptor and its stride word. This tree has no `make_listed`. Dynamic slots go through `make_at`, which writes the word itself.
- **Residency** (`residency.rs`, pool and texture admission). Rank 4.
- **Synchronous bake upload** (`BAKE_UPLOAD`, `execute_sync_internal`, `flush_for_bake`). Rank 5.
- **`release_tables`.** Already on `main` (`6726fb8`).

## Check

From `d:\GTA 6 inD3X\vt-coolfox-d16`, `CARGO_TARGET_DIR=C:\vt-eng`:

- `cargo check -p victory-shader -p victory-gpu` — finished, dev profile
- `cargo test -p victory-shader --lib typed_` — 2 passed: `typed_d16_table_uav_roundtrip_uint_sint_and_float`, `typed_non_d16_table_load_preserves_integer_bits` (227 other lib tests filtered out)
- `cargo test -p victory-gpu --lib` — `dynamic_slots_populate_and_clear_stride_table` and `integer_typed_buffer_views_are_marked_in_the_table_of_strides` passed

The game was not run. No game files were copied.

# Marvisak root-constant dword 0 (both engines)

Surgical port of Marvisak-VIctory `88daba4` (*Shaders: do not treat RootType::Constants dword 0 as an address base in Tracer::sum*, #2154). GPL-3.0-or-later, same terms as both trees. No game files.

**Credit:** Marvisak-VIctory (`d:\GTA 6 inD3X\Marvisak-VIctory`), `crates/victory-shader/src/resource.rs`.

Bases: NVIDIA `engine` `d53c03c`; AMD `engine-amd` `349b897`. Worktrees: `d:\GTA 6 inD3X\vt-marv-next-eng`, `d:\GTA 6 inD3X\vt-marv-next-amd`, branch `feat/marvisak-next` on each repo.

`Tracer::sum` treated dword 0 of every root parameter as an address base. Dword 0 of `RootType::Constants` then failed as an SMEM soffset ("an offset from a root parameter") and, added to a descriptor table or root descriptor, cancelled that base because both terms carried one. The guard matches the donor: dword 0 is a base only when the parameter is not root constants. A 64-bit pointer in root constants still has no address base, and Best's existing compute raw-address path still records it as title memory.

## Landed

| Tree | Branch | Base | Commit |
| --- | --- | --- | --- |
| `engine` (NVIDIA) | `feat/marvisak-next` | `d53c03c` | `40bb02ee5e781936990595d73584f8a49732bf72` |
| `engine-amd` | `feat/marvisak-next` | `349b897` | `db592cf09159556acdcdc2bae135d50cf5a08b89` |

Donor tests `root_constant_zero_offsets_tables_and_root_descriptors` and `root_constant_zero_offsets_emit_to_dxil` are in `resource.rs`. Two donor cases do not exist on Best:

- A root constant spilled past the user SGPRs. The donor records that load as `USER_DATA`. Best has no such address class.
- `global_load` of `v0` plus the constant pointer, and the buffer load/store in the first shader. Best refuses those as "an address with two computed terms" and does not map that reason to title memory. The scalar loads, the descriptor offset, the constant pointer's `s_load` (title memory), and the DXIL emit of the same pattern are what the tests check. Best's `HostShader` has no `memory` flag; the emit test checks that user-data dword 0 of the constant parameter is read, then validates DXIL when `dxil.dll` is present.

## Named candidates not ported

The gap-audit list does not fit both engines as a small splice. Each still has a donor test, and the symbol the test calls is absent from both Best trees.

| Commit | Why it waits |
| --- | --- |
| `4a53da7` kill_exit | Donor `Lanes::kill_exit` / `discards`. Best's `structure.rs` has `Lanes` and no discard set. The test asserts `s.discards`. |
| `7ac1f54` POPS seed | Donor seeds `self.pops` when `initialized_sgprs == n + 1`. NVIDIA has no ordered-section seed. AMD's `pops_collision` is a different heuristic and already returns 0. The test is a WARP draw in `synthetic_tests.rs`. |
| `366a978` / `120233c` | `dead_on_edge` and `Lower::konst` are not in either `lower.rs`. Best tracks missing values with `stale`, not that edge liveness. |
| `136e39d` / `106377d` | `Tracked::saved` / `refreshed` and `copy_back_marked` are not in either tree. `guard_aliases` (keep a block changed when another mapping cannot be guarded) is NVIDIA `watch.rs` and AMD `cover`. See `_marvisak_watch_chain_port.md`. |

## Test

`CARGO_TARGET_DIR=C:\vt-eng` / `C:\vt-amd`, from each worktree:

```text
cargo test -p victory-shader --lib --locked -- root_constant_zero_offsets
```

Both: `root_constant_zero_offsets_tables_and_root_descriptors` and `root_constant_zero_offsets_emit_to_dxil` ok (2 passed).

No game run.

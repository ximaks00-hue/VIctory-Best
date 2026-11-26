# DexNom FidelityFX / FSR HLE (gap-audit rank 11)

Surgical port assessment for **DexNom/VIctory** (`d:\GTA 6 inD3X\VIctory`, donor HEAD `64bd58f5fb794216894bc0e33e03a3a64d19c347`) onto **VIctory-Best** `engine-amd/` (`ef8193a`). GPL-3.0-or-later for our code; no game bytes in the repo. Product target: AMD **FSR Quality 4K** preset (1440p render → 3840×2160), not a second engine tree.

Marvisak/VIctory (`d:\GTA 6 inD3X\Marvisak-VIctory`) carries an **older, smaller** `fidelityfx.rs` (~18 KB vs DexNom ~28 KB). Prefer **DexNom** as the line-by-line donor; use Marvisak only where DexNom did not touch a symbol (e.g. early `external.rs` if identical).

## MIT SDK boundary (what is *not* in git)

| Asset | Role | Licence / policy |
| --- | --- | --- |
| `amd_fidelityfx_upscaler_dx12.dll` | PC FSR 4.x provider loaded from user folder | **AMD FidelityFX SDK (MIT)** — user-supplied, never committed |
| Sibling DLLs in the same folder | Provider dependencies (as shipped by SDK / runtime install) | Same — stay under `VICTORY_FIDELITYFX_DIR` or install `fidelityfx\` next to runtime |
| `amd_fidelityfx_loader_xbox.dll` / `amd_fidelityfx_upscaler_xbox.dll` | Title/console builds; HLE replaces **loader** exports only | Title files; translate path, do not redistribute |
| `bcpack-tables.bin` | Unrelated to FSR; already a documented exception | Not part of FSR port |

DexNom `docs/asset-policy.md` and Best `engine-amd/docs/asset-policy.md` agree: **no proprietary binaries in the repository.** Setup UX (DexNom `Setup-DexNomRuntime.ps1`) is out of scope for this port; Best already has `Best-Launcher.ps1` / `play-best.ps1`.

**Our** portable code is GPL-3.0-or-later. The MIT SDK applies only to the **prebuilt provider** the user points at; do not vendor SDK sources or DLLs into Best.

## Exact donor files and dependencies

### Primary (copy or diff onto `engine-amd`)

| Path (DexNom `VIctory`) | Lines / size | Target in Best |
| --- | ---: | --- |
| `crates/victory-hle/src/modules/fidelityfx.rs` | ~800 | `engine-amd/crates/victory-hle/src/modules/fidelityfx.rs` |
| `crates/victory-hle/tests/fidelityfx.rs` | ~640 | same (integration; `#[ignore]` without GPU + dir) |
| `crates/victory-hle/src/modules/mod.rs` | +`fidelityfx` + `serving()` gate in `all()` | same |
| `crates/victory-gpu/src/external.rs` | ~72 | **`engine-amd` lacks this module today** — prerequisite |
| `crates/victory-gpu/src/lib.rs` | `pub mod external` | same |
| `crates/victory-core/src/config.rs` | `fidelityfx_dir` / `VICTORY_FIDELITYFX_DIR` | `engine-amd/crates/victory-core` |
| `apps/victory/src/fsr_preset.rs` | presize Quality/Balanced/Performance | `engine-amd/apps/victory/src/` |
| `apps/victory/src/native_1440p.rs` | retail image patches for 1440p / FSR 4K | same (tightly coupled to `PreparedImage`) |
| `apps/victory/src/run.rs` | `VICTORY_FSR_4K`, `use_host_dir`, `serving()` ensure | merge into Best `run.rs` (no `RayOptions` block in Best today) |

Optional product polish (DexNom-only, not required for HLE compile):

| Path | Note |
| --- | --- |
| `apps/victory/src/play_launcher.rs` | Auto-sets `VICTORY_FIDELITYFX_DIR` from runtime `fidelityfx\` |
| `victory.example.toml` | `[paths] fidelityfx_dir` — Marvisak has a comment; Best `engine-amd/victory.example.toml` does not |

### `victory-hle` dependency surface (DexNom vs Best `engine-amd`)

DexNom pins **non-optional** `windows` with `Win32_Graphics_Direct3D12` and `Win32_Graphics_Dxgi_Common` on Windows for `fidelityfx.rs` and the ignored GPU test. Best `engine-amd/crates/victory-hle/Cargo.toml` only pulls `windows` under the `diagnostics` feature today — extending Windows deps (or a dedicated `fidelityfx` feature) is required for a default `cargo check -p victory-hle` on Windows.

### Runtime API used by `fidelityfx.rs` (must exist on `engine-amd`)

- `victory_gpu::external::{host_device, host_texture, prepare_input, output_written, finish_submitted, record}` — **missing module**; underlying hooks (`list::host_list`, `host::legal_state`, `texture::host_written`, `host::settle_for_fence`) **are present** on Best AMD.
- `victory_gpu::object::Object` — present.
- Loader/registry: `HleModule`, `hle_export!`, `HleResolver::classify` — present.

### What Best already has (without FSR HLE)

| Item | State |
| --- | --- |
| `VICTORY_FIDELITYFX_DIR` | **Preserved** in `play-best.ps1` path allowlist (not cleared with other `VICTORY_*`). Not read by `engine-amd` `victory-core` or `run.rs`. |
| FSR env / launcher preset | **Absent** — no `VICTORY_FSR_4K`, no launcher shortcut, no auto `fidelityfx\` folder. |
| `victory-hle` FidelityFX module | **Absent** — `modules/mod.rs` has no `fidelityfx`; title keeps using console loader DLLs (diagnostics: `amd_fidelityfx_loader_xbox.dll: 4 hle, 18 host`). |
| Shader / resource awareness | **Partial** — comments and paths in `victory-shader` `native.rs` / `resource.rs` for FidelityFX compiler layouts; unrelated to HLE bridge. |
| Console upscaler refusal | On NVIDIA diagnostics, `kernel` may **refuse** loading `amd_fidelityfx_upscaler_xbox.dll` as a host DLL (policy). DexNom HLE is intended to **avoid** running the broken console upscaler when the PC provider is active. AMD Best path should be checked for the same policy once `serving()` is wired. |
| Product docs | `COMPATIBILITY.md` / `PROGRESS.md` list FSR as **deferred**; `ATTRIBUTION.md` notes DexNom FidelityFX module absent from Best. |

## Surgical port vs `engine-fsr` crate

| Approach | Verdict |
| --- | --- |
| **Surgical port into `engine-amd`** (`victory-hle` + thin `victory-gpu::external` + `apps/victory` FSR prep) | **Preferred** — matches gap-audit row, same layout as Marvisak/DexNom, one resolver registry, no new workspace member. |
| **New `engine-fsr` / `victory-fsr` crate** | **Not recommended** — would still depend on `victory-gpu` list/resource texture bridging, `victory-loader` image prep, and private `list::with_state`; only adds boundary friction and duplicate feature flags. |

Suggested land order (minimal compile slices):

1. **`victory-gpu::external`** from `VIctory` / Marvisak (verify `list::with_state` is `pub(crate)` and signatures match Best AMD `list.rs`).
2. **`fidelityfx.rs` + `mod.rs` + unit tests** — module off registry until `use_host_dir` succeeds (DexNom semantics).
3. **`victory-core` path + `victory.example.toml` comment**.
4. **`fsr_preset.rs` + `native_1440p.rs` + `run.rs` hook** — product path behind `VICTORY_FSR_4K` (default off).
5. **`play-best.ps1` / launcher** — optional `-FsrQuality` setting `VICTORY_FSR_4K=quality` and documenting provider layout (no DLL shipping).

Worktree pattern (other Best ports): branch `feat/dexnom-fsr-amd` from `engine-amd` `main` `ef8193a`, e.g. `d:\GTA 6 inD3X\vt-amd-fsr`.

## No-game validation

```powershell
cd d:\GTA 6 inD3X\VIctory-Best\engine-amd
cargo check -p victory-gpu -p victory-hle -p victory-core
cargo test -p victory-hle --lib fidelityfx::tests
# GPU + user provider (ignored integration):
$env:VICTORY_FIDELITYFX_DIR = 'D:\path\to\folder-with-amd_fidelityfx_upscaler_dx12.dll'
cargo test -p victory-hle fidelityfx -- --ignored --nocapture
```

Success criteria without a title:

- Unit tests in `fidelityfx::tests` pass (backend rewrite, rectangle validation, `serving()` false without DLL).
- With a valid provider dir on AMD DXGI12 hardware: ignored test exercises retail-scale dispatch chain and readback (DexNom test file).
- `cargo check -p victory --bins` after `run.rs` / `native_1440p` merge.
- **No** requirement to run `victory run` / game for rank-11 sign-off.

Regression watch (in-game later, not rank-11 gate): FSR 4K + RT + `VICTORY_LEVELS_ON_DEMAND` interaction; DexNom City profile remained ~1 fps with RT+FSR — product expectations should stay conservative.

## Interaction with other gap items

- **Rank 7 bake-upload** blocked on **rank 8 `SHOW_AFTER`** (NVIDIA) — documented in `docs/_coolfox_bake_port.md`. **Does not block FSR HLE** on AMD; no shared symbols with `fidelityfx.rs`.
- **Rank 12 writeback** (DexNom) is a separate high-conflict layer; FSR port should not pull `writeback.rs` in the same commit series.

## Go / no-go

| | |
| --- | --- |
| **Recommendation** | **Go** for an **`engine-amd`-only** surgical port **after** landing `victory-gpu::external` (prerequisite ~1 file, low conflict). |
| **No-go** for | A standalone `engine-fsr` tree; vendoring AMD DLLs; blocking on bake/SHOW_AFTER; porting to NVIDIA `engine/` in the same PR (product preset is AMD-first per `MERGE_PLAN.md`). |
| **Defer** | DexNom `play_launcher.rs` auto-provider and full Setup.cmd parity until ignored GPU test passes on a maintainer RX card with SDK 4.1.2 provider. |
| **Risk** | `native_1440p.rs` retail hash lock (`b99f876b…`) — fails on non-matching exes by design; document in launcher. Console upscaler still runs if provider missing — same as DexNom. |

**Executive:** Rank 11 is a **medium, bounded** HLE + app prep slice. Best already reserves `VICTORY_FIDELITYFX_DIR` but has **zero** reader code; donor DexNom at `64bd58f` is the canonical source. Proceed on `engine-amd` once `external.rs` is in place; keep MIT provider outside git.
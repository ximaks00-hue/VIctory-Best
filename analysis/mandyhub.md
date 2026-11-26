# Mandyhub (Z-rox) — launcher analysis vs VIctory-Best orchestration

**Source tree:** `d:\GTA 6 inD3X\mandyhub` (Rust + egui/eframe, ~2k LOC orchestration; no engine crates).

**Compared scripts:** `VIctory-Best/scripts/play-best.ps1`, `Best-Launcher.ps1`, `build-best.ps1`.

## Executive summary

Mandyhub is a **community multi-repo launcher**: PortWatch catalog, shallow `git clone`, per-repo `cargo build -p victory`, then `victory run` with per-project `VICTORY_*` from that repo’s `scripts/play.ps1`. VIctory-Best is a **single-product dual-engine orchestrator**: vendored `engine/` + `engine-amd/`, curated presets in `play-best.ps1`, short `CARGO_TARGET_DIR` builds.

**Recommendation:** Do **not** vendor Mandyhub as VIctory-Best’s main launcher. **Do** port selected UX and preflight patterns into `Best-Launcher.ps1` / small PowerShell helpers. Treat any Rust copy as GPL-3.0-or-later with attribution (`ATTRIBUTION.md`); prefer **reimplementation** in PowerShell to avoid maintaining two GUIs and a Rust toolchain dependency for end users.

**Engine patches inside mandyhub:** **None.** Zero `native/patches`, no embedded Victory source. Runtime tweaks are **launcher-only env vars** (`VICTORY_TEXTURE_DROP_MIPS`, `VICTORY_AMBIENT`, Series S upscaler flags), not repo modifications.

---

## 1. License

| Location | Finding |
|---|---|
| `mandyhub/Cargo.toml` | `license = "GPL-3.0-or-later"` |
| `LICENSE` / `COPYING` | **Not present** in the checkout (license declared only in manifest + README credit line) |
| Dependencies | eframe, ureq, rfd, windows-sys, etc. (mostly MIT/Apache dual-licensed crates in `Cargo.lock`) |

**Implications for VIctory-Best (also GPL-3.0-or-later):**

- **Ideas / behavior:** no license issue.
- **Copying Mandyhub Rust source** into this repo: allowed under GPL-3, but must preserve copyright notices and document in `ATTRIBUTION.md`; combined work stays GPL-3.
- **Linking or shipping `mandyhub.exe` beside Best:** possible, but two launchers confuse the product story unless Best explicitly positions Mandyhub as an optional “community browser.”

---

## 2. Feature map (Mandyhub)

### PortWatch

- URL: `https://portwatch-vi.xyz/data/tracker.json`
- Parses `efforts[]`: `repo`, `branch`, `gpu`, FPS/render scores (field name obfuscated in source), `verification == "portwatch"`, `summary`.
- Filters archived / missing stats; drops repos whose names match obfuscated game-title patterns; sorts by composite score (`render*10 + fps + verified bonus`).
- UI: NVIDIA / AMD filter pills, refresh, “From portwatch-vi.xyz” label.

**Best overlap:** None today. Best does not consume PortWatch; it is not a catalog of third-party forks.

### Build profiles

- After clone: `detect_build_profile()` reads `Cargo.toml` for `[profile.diag]` → build `--profile diag`, else `release`.
- Build: `cargo build --profile <profile> -p victory --target-dir <workspace>/target/<repo_slug>`, `--locked` if `Cargo.lock` exists.
- Output: `target/<slug>/<profile>/victory.exe`; writes `built-from.txt` (git `HEAD` after build).

**Best overlap:** `build-best.ps1` and `play-best.ps1` already expose `-Build diag|release` and default **diag** with `diagnostics` feature—**stricter and Best-specific** (features, `C:\vt-eng` / `C:\vt-amd`). Mandyhub’s profile sniffing is useful for **generic** Victory repos Best does not control.

### Update checks

- Per installed repo: local `built-from.txt` vs `git ls-remote` (no full fetch).
- Auto every **15 minutes** + on demand; global slide-down “Update now / Later” with deferred `(repo, commit)` list.
- Update = re-run install job (`git fetch --depth 1` + `reset --hard` + rebuild).

**Best overlap:** None. Best tracks **local** sibling engines; no remote HEAD polling. Optional future: poll `engine` / `engine-amd` git remotes if those trees are not vendored-only.

### Install folders & lifecycle

- Default: `%LOCALAPPDATA%\Mandyhub` (`repos/`, `target/`, `cache/`, `data/`).
- User-chosen install root; **move** project trees between drives (`repos`, `target`, `cache`, `data`).
- Uninstall: delete repo clone, build target, shader cache; **saves** under `data/<slug>/` retained.
- Migration: rename old `%LOCALAPPDATA%\VI Launcher` → `Mandyhub`.

**Best overlap:** Best uses fixed repo layout (`VIctory-Best/engine*`, short paths). Per-repo cache dirs are a **good pattern** for `VICTORY_CACHE_DIR` / `VICTORY_DATA_DIR` if Best ever runs multiple experiments.

### Environment & game detection

**Game files**

- Requires: `game_scarlett_master.exe`, `MicrosoftGame.Config`, `common.rpf`, `data.rpf`, `levels.rpf`, `script.rpf`, `shaders.rpf`, `textures.rpf`.
- Normalizes folder vs exe path; shallow search under chosen dir; **“Find it for me”** scans drives C–Z up to depth 3 (skips Program Files, etc.).

**Toolchain** (`tools.rs`)

- Resolves `git` / `cargo` on PATH **or** standard install paths (Git, `%USERPROFILE%\.cargo`, `CARGO_HOME`).
- MSVC: `vswhere` + scan for `link.exe` under `VC/Tools/MSVC`.
- Optional **winget** install: Git, VS 2022 Build Tools (VCTools workload), Rustup.
- Augments subprocess `PATH` so nested `rustc`/`git` work when parent shell is stale.

**Launch env**

- Parses cloned repo `scripts/play.ps1` for `VICTORY_* = '...'` lines → applied before play.
- Player overrides: Series S mode (`--console series-s`, `VICTORY_OWN_UPSCALER`, `VICTORY_RENDER_SCALE`), beta toggles (8 GB VRAM textures, ambient), multiline `extra_env`, `VICTORY_DATA_DIR` / `VICTORY_CACHE_DIR` under workspace.
- Play: `victory run <game_dir>/game_scarlett_master.exe --execute` (not arbitrary exe path).

**Best overlap**

| Concern | Mandyhub | VIctory-Best |
|---|---|---|
| GPU vendor | PortWatch tags + manual filter | `play-best.ps1 -Vendor auto` (WMI) |
| VICTORY presets | Project `play.ps1` + UI toggles | **Authoritative** hashtable in `play-best.ps1` (NVIDIA vs AMD, `-Safe`, `-Port`, `-RayTracing`, `-More`) |
| Game exe | Fixed scarlett master name + file checklist | User picks **any** `.exe` via GUI |
| Build | Generic clone + `cargo` | `build-best.ps1` on pinned trees, `CARGO_TARGET_DIR`, `--features diagnostics` |
| Data/cache dirs | Per-repo under Mandyhub workspace | Inherited env paths only; not GUI-managed |

### UX-only (not orchestration logic)

- egui “glass” UI, slideshow backgrounds from `%LOCALAPPDATA%\Mandyhub\backgrounds`, install/play job log (4k lines cap).
- Borderless fullscreen: Win32 `EnumWindows` + style strip (`fullscreen.rs`) for game PID.
- Custom GitHub repos with malware warning dialog.

---

## 3. Reuse: ideas vs copy

| Item | Copy code? | Notes |
|---|---|---|
| PortWatch client + sorting | No (unless product becomes “hub”) | Different mission; network + moderation surface |
| Multi-repo clone/build/uninstall | No | Best = one curated stack |
| `detect_build_profile` | Reimplement in PS if needed | ~5 lines; already covered by `-Build` |
| `detect_launch_env` from `play.ps1` | Maybe reimplement | Useful if Best adds “import upstream play.ps1 overrides”; **precedence** must stay: Best presets > file > user `-More` |
| Game file checklist + drive search | **Reimplement in PS** | High UX value; no GPL issue |
| Toolchain detect + winget | **Reimplement in PS** | Port `tools.rs` logic before `Build both engines` |
| `built-from.txt` + `git ls-remote` | Optional PS helper | Only if tracking upstream engine remotes |
| `fullscreen.rs` | Copy only if shipping Rust helper | Small GPL module; WinForms launcher won’t use it unless separate binary |
| Entire egui app | **Do not vendor** | GPL OK but scope explosion vs WinForms launcher |

---

## 4. Vendor/adapt Mandyhub vs steal UX into Best-Launcher?

| Approach | Verdict |
|---|---|
| **Vendor `mandyhub/` as submodule and ship `.exe`** | **Not recommended** as primary Best UX. Users need Rust to build it; feature set targets **other people’s GitHub repos**, not dual-engine Best. GPL compliance + second maintenance line. |
| **Fork Mandyhub to add “VIctory-Best” as a pinned PortWatch/custom entry** | Weak fit: Best already lives locally with `play-best.ps1`; Mandyhub would still clone/build wrong tree unless heavily forked. |
| **Enhance `Best-Launcher.ps1`** | **Recommended.** WinForms is enough for: file checklist, Find game, toolchain status, diag/release, link to docs, optional advanced env textbox mirroring Mandyhub settings panel. |
| **CLI-only users** | Keep `play-best.ps1` / `build-best.ps1` as source of truth; GUI is thin wrapper (already the design). |

---

## 5. Victory engine patches in mandyhub?

**Confirmed absent.**

- No `engine/`, `crates/victory-*`, or `native/patches/`.
- Install pipeline only runs upstream project’s `cargo build -p victory`.
- Launcher-side-only behavior: env injection at play time (not patching source).

---

## 6. Ranked recommendations for VIctory-Best

Priority for orchestration / launcher work (**not** engine merges).

| Rank | Recommendation | Effort | Impact |
|---:|---|---|---|
| 1 | **Game files panel in `Best-Launcher.ps1`:** same `REQUIRED` list as Mandyhub; green/red chips; auto-set exe to `game_scarlett_master.exe` when folder valid | Low | Fewer “Play does nothing” support issues |
| 2 | **`Find game on drives` in PowerShell** (bounded depth, skip system dirs) — call before Browse | Low–Med | Parity with Mandyhub’s best onboarding trick |
| 3 | **Preflight in GUI:** `Test-Command git`, `cargo`, MSVC via `vswhere` / `link.exe` probe (port `tools.rs`) before “Build both engines”; optional winget message (no auto-install unless user opts in) | Med | Matches Mandyhub’s install gate; improves first-run |
| 4 | **Expose `Build` profile** (diag/release) in GUI; already in `play-best.ps1` | Low | Missing vs Mandyhub settings |
| 5 | **Graphics mode pills:** map Mandyhub Fast/Balanced/Best to `-More` or documented env (render scale / Series S) **only if** Best officially supports those runtime flags for both engines | Med | Avoid duplicating Mandyhub betas without A/B proof on Best binaries |
| 6 | **Document env precedence:** project `play.ps1` (if ever parsed) < `play-best.ps1` < `-More` / GUI advanced box | Low | Clarifies vs Mandyhub merge rules |
| 7 | **Per-session `VICTORY_CACHE_DIR` / `VICTORY_DATA_DIR`** under `%LOCALAPPDATA%\VIctory-Best` | Low | Shader cache hygiene without multi-repo manager |
| 8 | **Optional PortWatch link** (open browser to tracker) — not an in-app client | Trivial | Community discovery without GPL/network coupling |
| 9 | **Remote update check** for `engine`/`engine-amd` remotes | Low optional | Only if trees stay git-linked |
| 10 | **Do not integrate PortWatch catalog or multi-repo install** into Best core | — | Scope guard |
| 11 | **Do not ship Mandyhub as default launcher** | — | Product clarity |
| 12 | **Borderless fullscreen helper** | Low priority | Nice-to-have; game may recreate window; only if users request |

---

## 7. Quick comparison matrix

| Capability | Mandyhub | VIctory-Best |
|---|:---:|:---:|
| PortWatch catalog | ● | |
| Custom GitHub repos | ● | |
| Dual vendor engines (NVIDIA / AMD Best) | | ● |
| Curated VICTORY preset matrix | | ● |
| `-Port` / `-Safe` / kelvaroq-aligned switches | | ● |
| Generic third-party Victory build | ● | |
| Game file validation | ● | ○ (exe path only) |
| Toolchain detect + winget | ● | ○ (implicit in build) |
| Update notifications | ● | |
| Install folder / uninstall manager | ● | |
| GUI | egui native | WinForms minimal |
| Engine source patches | | ● (in `engine*`) |

Legend: ● = first-class, ○ = partial / CLI only.

---

## 8. Attribution note (if any code is ever imported)

Author credit in Mandyhub README: **Zettrox**; PortWatch data from portwatch-vi.xyz; runtime built on Marvisak VIctory. If copying Rust sources, cite `https://github.com/Z-rox/mandyhub` (or exact fork used) and GPL-3.0-or-later in `ATTRIBUTION.md`.

---

## 9. Suggested next doc touch (optional)

Add a row to `analysis/README.md` pointing here if Mandyhub stays a reference launcher for the ecosystem.
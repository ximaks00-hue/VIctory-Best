# Mandyhub-inspired launcher UX (VIctory-Best)

**Credit:** UX patterns reimplemented from [Z-rox/mandyhub](https://github.com/Z-rox/mandyhub) (GPL-3.0-or-later, author **Zettrox**). VIctory-Best does **not** vendor the Mandyhub Rust/egui app—only selected onboarding and preflight behavior in PowerShell.

**Implementation:**

| Idea (Mandyhub) | VIctory-Best location |
|-----------------|----------------------|
| Game file checklist (`REQUIRED[]`) | `scripts/Best-Launcher.ps1` + `scripts/Best-Launcher-Helpers.ps1` |
| “Find game on drives” (depth 3, skip system dirs) | `Search-VictoryGameOnDrives` in helpers |
| Toolchain preflight (git, cargo, MSVC via vswhere / `link.exe`) | `Get-VictoryToolchainStatus` in helpers; gate before **Build both engines** |
| Build profile (diag / release) | GUI combo → `play-best.ps1 -Build` / `build-best.ps1 -Build` (already supported in CLI) |

**Not ported (by design):** PortWatch catalog, multi-repo clone/build, egui UI, auto winget install, update notifications. See `analysis/mandyhub.md`.

**Related:** `scripts/play-best.ps1` remains the authoritative preset matrix (`-Safe`, `-Port`, `-RayTracing`, `-Residency`, `-More`).
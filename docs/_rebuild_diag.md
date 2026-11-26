# VIctory-Best diag rebuild (2026-11-26)

Rebuild from `d:\GTA 6 inD3X\VIctory-Best`:

```powershell
.\scripts\build-best.ps1 -Vendor nvidia -Build diag
.\scripts\build-best.ps1 -Vendor amd -Build diag
```

User-noted HEADs at session start: `engine` `77d8bd6`, `engine-amd` `5983166`.

## Engine commits at build time

| Tree | Full SHA | Short | Tip message |
|------|----------|-------|-------------|
| `engine` (NVIDIA) | `77d8bd65267c80053c5d799157972ab61127e998` | `77d8bd6` | gpu: optional VICTORY_NO_DRAWS CPU ceiling diagnostic (kelvaroq 0061) |
| `engine-amd` (AMD) | `5983166fd8bc9de81c7c60c423581b905ff53210` | `5983166` | shader(amd): seed the POPS collision id with a distinct wave id |

## Outputs

| Vendor | Path | Exists | Size (bytes) | LastWriteTime (UTC+2) | Result |
|--------|------|--------|--------------|------------------------|--------|
| NVIDIA | `C:\vt-eng\diag\victory.exe` | yes | 10,816,512 (~10.3 MiB) | 2026-11-26T16:59:57+02:00 | **PASS** |
| AMD | `C:\vt-amd\diag\victory.exe` | yes | 15,096,832 (~14.4 MiB) | 2026-11-26T17:01:40+02:00 | **PASS** |

Build profile: `diag` with `--features diagnostics --bins`, `cargo build --locked`, `CARGO_TARGET_DIR` = `C:\vt-eng` / `C:\vt-amd`.

Cargo reported: NVIDIA recompile ~57.77s on `77d8bd6`; AMD recompile ~1m 42s on `5983166`.

## Summary

- **NVIDIA:** PASS (`engine` `77d8bd6`, ~57.77s, 10,816,512 bytes)
- **AMD:** PASS (`engine-amd` `5983166`, ~1m 42s, 15,096,832 bytes)
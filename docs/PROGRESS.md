# Progress (engineering log)

**Product status (canonical):** [`STATUS.md`](STATUS.md) · **Model:** [`ARCHITECTURE.md`](ARCHITECTURE.md)

## Product shell (this wave)

- `docs/ARCHITECTURE.md` — core + dual backends, GAME_DIR, modes
- `docs/STATUS.md` — readiness table
- `scripts/GameDir.ps1` — GameDir contract / LinkExe
- `scripts/Play.ps1` — single product entry (Safe + Residency + Series X)
- `play-best.ps1` — `--console`, `VICTORY_GAME_DIR` / cache-best defaults
- README rewritten as product face

## Backend HEADs

| Tree | HEAD |
|---|---|
| `engine/` | `dcc650d` |
| `engine-amd/` | `5f9a2c3` |
| Best root | `b420491`+ |

## Next toward “correct product complete”

1. First measured Play on user dump → fill STATUS “in-game A/B”
2. Keep Safe as product mode until ASYNC pin rewrite
3. Monorepo GPU split only after Play loop exists (non-blocking)

# Vertex — donor report

`d:\GTA 6 inD3X\Vertex` · [proneonn/Vertex](https://github.com/proneonn/Vertex) · HEAD `33f26c4` · GPL-3 · ~130 commits.

## Identity

VIctory fork with product launcher (`Launcher.cmd` / `start.ps1`). Claims ~7–10 fps in world, tens of minutes. Self-reported.

## Unique vs Best

| Item | Vertex | Best | Verdict |
|---|---|---|---|
| `victory-loader/console_ops.rs` — Zen SSE4a/etc. `#UD` emulation for Intel | Yes | **Landed** both loaders, after `console_insn` | `docs/_vertex_console_ops_watch_apart_port.md` |
| `VICTORY_WATCH_APART=1` parallel page askings | Yes | **Landed** NVIDIA opt-in; AMD already `Asking` | same port note |
| 16-bit buffer views keep bits | Recent | Likely via VI-BR/Vertex lineage — **diff** | Verify |
| Launcher UX | Yes | Best has Play/GUI | Later / ideas |

## Order

1. Port `console_ops` + crash hook into both Best loaders (tests in donor `console_ops/tests.rs`). **Done** — `console_insn` stays first.
2. Port `WATCH_APART` into both `watch.rs` trees. **Done** on NVIDIA (`VICTORY_WATCH_APART=1`, default off). AMD already asks different pages side by side via `Asking`; the env only logs. `PORT_GUARD` Claims and Mapping were not edited.

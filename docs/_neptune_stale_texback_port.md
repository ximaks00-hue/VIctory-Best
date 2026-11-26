# Neptune stale-keep + texback modes (both engines)

Surgical GPL-3 port from **zm0kiemedia/Neptune_VI** (`descriptor/host.rs`, `texback.rs`, `resource::title_texture`). No GPL-2 copied. No commit in this slice.

## Problems

| Symptom | Cause | Fix |
|---|---|---|
| Black sky / black textures after view churn | Slots nulled immediately when a newer view stale-outs an older one or title unmaps streaming memory | **STALE_KEEP_MS**: keep showing host copy, expire later |
| Ocean foam / black water patches on texback | Copy-back ran in non-linear swizzle modes | **TEXTURE_BACK_MODES** default `0` (linear only) |

## Landed

### STALE_KEEP (`engine/` + `engine-amd/`)

- `STALE_KEPT[3]`, `stale_keep_ms()` / `stale_expire_ms()` env (defaults **10_000** / **120_000** ms)
- `HostHeap`: `stale_at`, `stale_line`; `stale_kept` before `unmake` in `mirror` / flip / stale paths; `texture_slot_gone`
- `stale_expire` via `texture_stale_expire()` in texture pass upkeep (`draw.rs`)
- `keep` clears `stale_at` when remade; `unmake` clears `stale_at`
- Frame line: `STALE_KEPT` counters in `host.rs`
- **AMD gap:** `VICTORY_TEXTURE_AWAY_MS` away-delay kept alongside stale-keep (Best-only)

### TEXTURE_BACK_MODES (both)

- `resource::title_texture` → `(Layout, at, size, mode)` with `plane.layout.desc.swizzle.0`
- `texback::modes_allowed()` from `VICTORY_TEXTURE_BACK_MODES` (unset → `"0"`)
- `Target::new`: skip non-addressable layouts and disallowed modes

## Env

| Var | Default | Effect |
|---|---|---|
| `VICTORY_STALE_KEEP_MS` | `10000` | `0` = null stale texture slots at once (pre-port) |
| `VICTORY_STALE_KEEP_MAX_MS` | `120000` | Cap before forced null |
| `VICTORY_STALE_EXPIRE_NULL=1` | off | Expire at keep ms, not max |
| `VICTORY_TEXTURE_BACK_MODES` | `0` | Comma tile modes allowed for ocean readback |

## Verify

```text
cargo check -p victory-gpu   # engine/
cargo check -p victory-gpu   # engine-amd/
```

Both **OK** (2026-11-26).

## Not ported

- Neptune `texture_sweep` / `VICTORY_KEEP_OTHER_VIEWS` mirror branch (Neptune-only black-sky adjunct)
- `HEAP_FAST` → **`docs/_victory_amd_heap_fast_port.md`**
- write-watch s2 → **`docs/_victory_amd_watch_s2_port.md`**; watchdog / water/FG — per triage queue
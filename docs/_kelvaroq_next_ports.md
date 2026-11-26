# kelvaroq next ports (0038, 0046–0048) after mesh + watch land

Read-only assessment **2026-11-26**. Assumes **0041 mesh launch** and **0045 watch reservation** are merged on both engines; **0040 async-submit default-on** already on `engine` (`bbed590`) and `engine-amd` (`b116a40`). Sources: `kelvaroq/native/patches/` and `docs/_kelvaroq_patch_plan.md`. Do not `git apply`; port by symbol.

Measurement context (kelvaroq RTX 5080, 300 s): **0038** sits in the 235→198 ms band (not isolated); **0046+0048** tail: median ~115.5→108.5 ms, p95 ~568→262 ms after submit/async path is warm.

---

## Summary table

| Patch | `engine` symbols present? | `engine-amd` symbols present? | Kelvaroq patch scale | Realistic port (surgical vs rewrite) | Safe default | VItoriaBr / AMD PORT | Order after 0041+0045 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **0038** direct constants + `fill_ahead` pieces | **No** — no `CONSTANT_VIEWS`, `direct_constant`, `VICTORY_DIRECT_CONSTANTS`; `fill_ahead::on()` + global `WAIT` (`host.rs` ~3605+) | **No** — no direct constants; **no `fill_ahead` module at all**; constants still `defer_constants` + upload (`draw.rs` ~3724) | 2 files, **10** `@@` hunks | **engine:** ~6 surgical + **`fill_ahead` submodule rewrite** (~4 hunks inside `mod fill_ahead`). **AMD:** **draw rewrite-lite** (adapt `constant_at(..., buffer, gpu, ...)` + `scratch_held`); **fill_ahead half deferred or full port from `engine`** | Kelvaroq: `VICTORY_DIRECT_CONSTANTS` **on** unless `=0`; `VICTORY_FILL_WAIT` unchanged. Ship with **default-on direct constants** only after `cargo check` + constant-binding smoke; piecewise `ahead()` is behavior-changing — keep revert via env | **NVIDIA:** `SLOT_VIEWS` is a **root SRV table** (`draw.rs` ~1759, `pipeline/host.rs`); 0038 only touches **`View::Constant` in dynamic descriptor tables** — no conflict if you do not bind constants through `SLOT_VIEWS`. **AMD:** `VICTORY_PORT_CONSTANTS=1` (`port.rs`) already in-place constant ring — **gate** `direct_constant()` when port owns that VA range or you double-bind / skip fills | **1 — NVIDIA first**, then AMD draw path; pair with **0039 rebar** on NVIDIA only if alignment misses stay high |
| **0046** async-present null-fence + `frame_wait` | **Partial** — `present_behind()` + `Held::Present(texture, …)` (`queue.rs` ~102–175); **no** `async_present()`, **no** `frame_wait.rs`. `fence.rs` null event → `settle_for_fence` / `E_NOTIMPL` (~99–116), not async-present wait loop | **Partial** — present already on `queue/behind.rs` line; **no** `VICTORY_ASYNC_PRESENT`. Same **null-fence gap** (`fence.rs` ~106–124) | 5 files, **~70** `@@` hunks | **Do not port kelvaroq `Held::Present(Box<dyn FnOnce>)` or queue worker rewrite.** **Surgical: 3–6 hunks** — `fence.rs` null branch keyed off `present_behind()` (engine) / `behind::on()` (AMD); optional new `frame_wait.rs` + `lib.rs` mod (metrics only); **0–2** queue hunks only if title needs 4 ms worker timeout (fork may already cover). Kelvaroq **~70 hunks → ~5** | Null-fence path **off** unless async present / behind submit active (same guards as kelvaroq). **`frame_wait`:** opt-in diagnostics, not default behavior | No SLOT_VIEWS / PORT conflict. **Requires 0040** (already on). On AMD, fixing fence is **prerequisite** to trusting default async submit + in-line present | **2 — before 0048** on both trees |
| **0047** signature order / lane masks / `cached_compute` | **Partial** — `unknown_pipeline` for **both** `0x1c8` and `0x218` (`device.rs` ~349–441); **no** `cached_compute`; **no** `VICTORY_WAVE_ZERO_MASK` (has `VICTORY_WAVE_OWN_BITS`, `own_bits.rs`). Signature: **console element order, no sort** (`container.rs` ~91–95, VItoriaBr) | **Partial** — same **missing `cached_compute`** (`device.rs` ~452–455). Signature: **kelvaroq sort already** (`container.rs` ~100–118). **No** `VICTORY_WAVE_ZERO_MASK`; `needs_every_lane` / `LANE_MASK` path | 7 files, **17** `@@` hunks | **NVIDIA: ~8 surgical, skip 2 files** — port `cached_compute` (`device.rs` + `pipeline.rs` + test), `lower.rs` zero-mask + test file; **do not apply `container.rs` hunk**. **AMD: ~6 surgical, skip `container.rs`** — only `cached_compute` + zero mask vs `needs_every_lane` | `cached_compute`: always safe (miss → null out, retry `0x1f0`). **`VICTORY_WAVE_ZERO_MASK` default on** with **`=0` rollback**; run `victory-shader` tests + keep `reconcile_row_interp` green on NVIDIA | **NVIDIA: applying kelvaroq signature sort breaks VItoriaBr** (`reconcile_row_interp`, `signature_keeps_the_console_element_order_within_a_row`). **AMD PORT:** orthogonal to PSO slot / wave mask; no change to `port.rs` / `VICTORY_PORT_CONSTANTS` | **4 — last** of this batch; can land **`cached_compute` alone** first (diagnostics already spam `slot=0x218` in `engine/diagnostics/`) |
| **0048** async-present default | **Partial** — `present_behind()` requires **`VICTORY_ASYNC_PRESENT=1`** or `alt` (`queue.rs` ~106–110); kelvaroq `async_present()` **not named** | **N/A as separate flag** — present semantics tied to **`behind::on()`** (`behind.rs` ~647+); no env for present-only default flip | 1 file, **1** `@@` hunk | **engine: 1 surgical hunk** — flip init to `is_none_or(|v| v != "0")` while preserving `alt`. **AMD: 0 kelvaroq hunks** — document behavior; optional doc-only unless you add explicit present-async env (not recommended) | **engine:** default-on only **after 0046 fence**; keep **`VICTORY_ASYNC_PRESENT=0`**. Preserve **`alt`** mode in fork | None with SLOT_VIEWS / PORT | **3 — engine only**, immediately after 0046 |

---

## 0038 `direct-constants` (detail)

### Symbol / path existence

| Item | `d:\GTA 6 inD3X\VIctory-Best\engine` | `d:\GTA 6 inD3X\VIctory-Best\engine-amd` |
| --- | --- | --- |
| `CONSTANT_VIEWS`, `direct_constants()`, `direct_constant()` | Absent (`draw.rs`) | Absent |
| `VICTORY_DIRECT_CONSTANTS` | Absent | Absent |
| `fill_ahead::ahead` + piecewise `WAITING` | Absent — still `fill_ahead::on()` + `WAIT` (`host.rs` ~3617–3650, ~3529–3554 call sites) | Absent — module missing |
| `shadow::find`, `Shadow::refresh`, `Shadow::gpu` | Present (`shadow.rs`) | Present (`shadow.rs`) |
| Constant binding site | `View::Constant` → `defer_fill` + `constant_at(index, gpu, size)` (~3916–3922) | `defer_constants` + `constant_at(index, &buffer, gpu, size)` (~3724–3731) |

### Surgical vs rewrite

- **Kelvaroq patch:** 2 files, 10 hunks — not applicable verbatim (HEAD diverged).
- **`engine`:** Insert ~55 lines + one branch in `draw.rs` (**surgical**). Replace global `WAIT` with per-64KiB set in existing `mod fill_ahead` (**localized rewrite**, ~120 lines, same module). Two call-site renames `on()` → `ahead(src, len)` in `blocked_by` paths (**surgical**). Optional fps line in `late_line` (**surgical**).
- **`engine-amd`:** Direct-constant path is **surgical in intent** but must be **hand-merged** (extra `buffer` arg, `scratch_held`). Without `fill_ahead`, either **skip wait coalescing half** (smaller win) or **port `fill_ahead` from `engine`** first (**medium rewrite** in split `host.rs`).

### Safe default

- Match kelvaroq: `VICTORY_DIRECT_CONSTANTS` default **on**, opt out with `=0`.
- Piecewise fill waits: no separate env; behavior change from first “bad ahead” fill. Consider staging: land code with `VICTORY_DIRECT_CONSTANTS=0` for one commit, then flip default after game A/B.

### Conflicts

- **VItoriaBr `SLOT_VIEWS`:** unrelated binding path; verify no code sets constant views via slot 252.
- **AMD `VICTORY_PORT_CONSTANTS`:** port heap already avoids upload fills for ring constants — **exclude those addresses** in `direct_constant()` or respect `port::on()`.

### Recommended order

**First** in the post-mesh/watch queue on **`engine`**, then AMD draw (+ optional `fill_ahead` port). Before **0039 rebar** on NVIDIA if logs show many “filled” constant views.

---

## 0046 `async-present-frame-waits` (detail)

### Symbol / path existence

| Item | `engine` | `engine-amd` |
| --- | --- | --- |
| Async present path | `present_behind()`, `send_behind()`, `Held::Present(texture, state, frame)` | `Job::Present` on `behind.rs` lane (~576, ~831) |
| `async_present()` | **Missing** (use `present_behind()`) | **Missing** (use `behind::on()` + in-line present) |
| Null-event wait for queued signal | **Missing** — `E_NOTIMPL` / `settle_for_fence` only | Same |
| `frame_wait.rs` | **Missing** | **Missing** |
| Kelvaroq `Held::Present(Box<dyn FnOnce()>)` | **Not present** (keep fork design) | N/A |

### Surgical vs rewrite

- **Kelvaroq:** 5 files, ~70 hunks — mostly **queue worker + Present enum redesign** → **reject as wholesale port**.
- **Victory-Best target:** **3–6 hunks** — core is `fence.rs` `set_event_on_completion` when `event.is_null()` && async present/behind; mirror kelvaroq CreateEventW + 4 ms poll + mapped fence check. Optional **`frame_wait.rs`** (new file, ~200 lines, metrics). **Do not** replace `Held::Present` or port kelvaroq `host.rs` timing hooks unless needed.

### Safe default

- Fence behavior gated on **already-enabled** async present (`present_behind()` true) or AMD `behind::on()`.
- Ship **0046 without changing present default** (0048).

### Conflicts

- None with SLOT_VIEWS / PORT.
- **Ordering:** enabling present-before-fence regressions p95; plan and diagnostics agree.

### Recommended order

**Second** — both engines, **before 0048** on NVIDIA.

---

## 0047 `signature-order-lane-masks` (detail)

### Symbol / path existence

| Item | `engine` | `engine-amd` |
| --- | --- | --- |
| `pipeline::cached_compute` @ slot `0x218` | **Missing** — `unknown_pipeline::<0x218>` | **Missing** |
| Signature row order kelvaroq | **Intentionally not kelvaroq** (VItoriaBr console order) | **Already kelvaroq** (sorted by register + name offset) |
| `VICTORY_WAVE_ZERO_MASK` | **Missing** | **Missing** |
| Related | `VICTORY_WAVE_OWN_BITS`, `reconcile_row_interp` | `needs_every_lane`, `LANE_MASK` |

### Surgical vs rewrite

- **Kelvaroq:** 7 files, 17 hunks.
- **`engine`:** Apply **~8 hunks** from `device.rs`, `pipeline.rs`, `pipeline/host.rs` (if any), `lower.rs`, `mod.rs`, `wave64_tests.rs` — **skip `container.rs` entirely**.
- **`engine-amd`:** **~6 hunks** — same minus `container.rs` and minus NVIDIA-only reconcile assumptions.

### Safe default

- `cached_compute`: no env; miss is benign (title retries `0x1f0`).
- `VICTORY_WAVE_ZERO_MASK`: kelvaroq default **on**, `=0` off — add only if `empty_and_copied_wave_masks…` passes alongside existing own-bits tests.

### Conflicts

- **NVIDIA VItoriaBr:** signature sort **must not** land; breaks validator metadata vs `reconcile_row_interp`.
- **AMD:** no signature port needed; **zero mask** must be checked against `needs_every_lane` refusal paths in `emit/mod.rs`.

### Recommended order

**Fourth (last)** in this set — correctness / log noise, not primary FPS. Split commit: **`cached_compute` first**, zero mask second.

---

## 0048 `async-present-default` (detail)

### Symbol / path existence

| Item | `engine` | `engine-amd` |
| --- | --- | --- |
| Present default | `present_behind()` — **opt-in `=1`** (~106–110) | Submit behind **default-on**; present follows **behind line** — no `VICTORY_ASYNC_PRESENT` |

### Surgical vs rewrite

- **Kelvaroq:** 1 hunk in `queue.rs` (`async_present()` default).
- **`engine`:** **1 hunk** — same semantics on `present_behind()` init (respect `alt`).
- **`engine-amd`:** **No file change** for 0048 unless product wants explicit present env (not in kelvaroq AMD semantics).

### Safe default

- **Only after 0046** on `engine`. Default-on with `VICTORY_ASYNC_PRESENT=0` escape hatch.
- AMD: rely on existing **`behind::on()`**; validate null-fence under default async submit.

### Conflicts

- None with SLOT_VIEWS / PORT.

### Recommended order

**Third** on **`engine` only**, immediately after 0046.

---

## Recommended port sequence (after 0041 + 0045 land)

```text
engine:  0038 → 0046 (fence [+ optional frame_wait]) → 0048 (present default) → 0047 (cached_compute, then zero mask)
engine-amd: 0038 (draw; fill_ahead optional) → 0046 (fence only) → (skip 0048) → 0047 (cached_compute, then zero mask)
```

Parallel track after **0038** on NVIDIA if metrics show fill pressure: **0039 rebar** (not in this doc).

### Verification (no game)

From each engine root (per `docs/_kelvaroq_patch_plan.md` §5):

```powershell
cargo check -p victory-shader -p victory-gpu -p victory-hle --offline
cargo test -p victory-shader --lib --offline
cargo test -p victory-gpu --lib fence --offline
```

After 0047: add shader tests from patch (`cached_compute_miss…`, `empty_and_copied_wave_masks…`) — **do not** add `packed_signature_rows_follow_their_name_offsets` on NVIDIA.

### Explicit non-actions

- Do **not** port kelvaroq **0046** `Held::Present(Box<dyn FnOnce>)` or full **queue.rs** worker patch.
- Do **not** port **0047** `container.rs` signature sort on **`engine`**.
- Do **not** add **`VICTORY_ASYNC_PRESENT`** on **`engine-amd`** for 0048 parity.

---

## File path reference (absolute)

| Role | Path |
| --- | --- |
| Patches | `d:\GTA 6 inD3X\kelvaroq\native\patches\0038-direct-constants.patch`, `0046-async-present-frame-waits.patch`, `0047-signature-order-lane-masks.patch`, `0048-async-present-default.patch` |
| NVIDIA GPU | `d:\GTA 6 inD3X\VIctory-Best\engine\crates\victory-gpu\src\{draw,host,fence,queue,device,pipeline}.rs` |
| NVIDIA shader | `d:\GTA 6 inD3X\VIctory-Best\engine\crates\victory-shader\src\emit\{container,lower,mod}.rs` |
| AMD GPU | `d:\GTA 6 inD3X\VIctory-Best\engine-amd\crates\victory-gpu\src\{draw,host,fence,device,queue\behind,port}.rs` |
| AMD shader | `d:\GTA 6 inD3X\VIctory-Best\engine-amd\crates\victory-shader\src\emit\{container,lower,mod}.rs` |
| SLOT_VIEWS / VItoriaBr | `d:\GTA 6 inD3X\VIctory-Best\docs\_vitoriabr_port.md` |
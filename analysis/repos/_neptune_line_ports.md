# Neptune / victory-amd line — port queue

Verified 2026-11-26. All GPL-3.

| Rank | Candidate | Source | Engines | Status |
|---:|---|---|---|---|
| **1** | Indirect sanitize-after-writer + `INDIRECT_RAW=3` | Neptune_VI | **both** | **landed** `_neptune_indirect_sanitize_port.md` |
| **2** | Black sky `STALE_KEEP_MS` | Neptune_VI | both | **landed** `_neptune_stale_texback_port.md` |
| **3** | `TEXTURE_BACK_MODES` filter | Neptune_VI | both | **landed** `_neptune_stale_texback_port.md` |
| **5** | Write-watch s2 / `JOURNAL_FREE` | victory-amd | both | **landed** `_victory_amd_watch_s2_port.md` |
| **4** | `HEAP_FAST` | victory-amd | both | **landed** `_victory_amd_heap_fast_port.md` |
| **7** | `SYNC_SKIP` | victory-amd | both | **landed** `_victory_amd_sync_skip_port.md` |
| **6** | `PS_QUAD_READS` | victory-amd | both | **landed** `_victory_amd_ps_quad_port.md` |
| **8** | `CLAMP_BATCH` | Neptune_VI | **NVIDIA** (AMD skip: has `INDIRECT_BATCH`) | **landed** `_neptune_clamp_batch_port.md` |
| **9** | `PAGE_LIST` | klbf-lab | **both** | **landed** `_klbf_page_list_port.md` |
| — | core ocean `TEXTURE_BACK` | — | — | **landed** Best |
| — | AnyXboxX tree | AnyXboxX | — | skip (use Neptune) |
| — | victory-amd root zips/png | — | — | **never ship** |

# cool_fox bake-upload sync path (NVIDIA engine)

Landed as `a9a056c` on `engine` main by [bake](e797bdd3-c88c-4467-a1f9-97ec59e0493a) after SHOW_AFTER (`1051790`).

## Landed

- `VICTORY_BAKE_UPLOAD` — off unless set and not `=0`
- Dedicated host list for decoration-bake uploads; fence wait; publish via SHOW_AFTER flip path (incl. d16 stride)
- Settles in-flight flips first; closed heap-worker lists run on that fence; open-list holds copy onto the bake list
- `VICTORY_BAKE_SOURCES` stays on the title list; residency bake floor unchanged

Launcher: `-Bake` or NVIDIA `-Residency` sets `VICTORY_BAKE_UPLOAD=1`.

## Credit

codec-d/cool_fox (GPL-3.0-or-later). Earlier skip note (entanglement before SHOW_AFTER) is obsolete.

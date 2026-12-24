# Phase 3, Plan 2: The Show with its Media

**Goal:** one folder with the show and all its media, which works on any
computer.

**Spec:** [design](../specs/2026-12-24-fauste-live-design.md) §6 (S7).

**Approaches considered:** a single compressed file (it must be opened before
the show, and damage to it loses everything); moving the media next to the open
show (it changes the originals); a new folder with copies. The last one.

## Tasks

- [x] Store: `save_portable`, with its progress, its stop and what is missing.
- [x] Link: the show travels with its id, so that the copy keeps its outputs on
      this computer.
- [x] Interface: the menu, the folder dialog, and the page with the progress and
      the result.
- [x] Documentation and pull request.

## Rulings during the work

- Ruling: the operator chooses where, and the folder is always a new one — so
  nothing can be written over — if wrong, the folder is renamed by hand.
- Ruling: a copy that is stopped or fails removes its own folder — half a show
  looks like a whole one — if wrong, it is made again.
- Ruling: it is not started in Show — the disk is of the sound — if wrong, one
  click goes to Rehearsal.
- Ruling: a missing file keeps its place in the copy — it works as soon as the
  file is put there — if wrong, its cue asks for the file, as always.
- Ruling: closing the window during a copy leaves its folder, with no show file
  in it — the window does not wait for a disk — if wrong, it is deleted by hand.
- The tests were written with the code.

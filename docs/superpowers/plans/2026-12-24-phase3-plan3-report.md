# Phase 3, Plan 3: Awake, and the Report of the Show

**Goal:** the computer does not sleep during a show, and what happened in it is
written for people to read.

**Spec:** [design](../specs/2026-12-24-fauste-live-design.md) §9.1 (A1) and §9.2
(I1, I2).

**Approaches considered:** exporting the log (it is made for developers, and it
has no names of cues); making the report from the states that the engine
publishes (their moments are those of the look, not of the deed); records that
the director makes with their moment, and a thread that writes them. The last
one. To stay awake: own code for each system (it needs `unsafe`, which is
forbidden here), or the `keepawake` library (MIT). The library.

## Tasks

- [x] Engine: `Record` and `Happened`, with the moment of each one.
- [x] Store: `Reporter`, one CSV table for each show, on a thread of its own.
- [x] Engine process: the report in the language of the screen; the `Awake`
      thread; a notice when the system refuses.
- [x] Interface: the menu that opens the folder of the reports.
- [x] Documentation and pull request.

## Rulings during the work

- Ruling: the sleep that is prevented is the one by itself, not the one that the
  operator asks for — it is their computer — if wrong, an option.
- Ruling: it is let go a minute after the last sound of a rehearsal — a silence
  between cues must not turn the screen off — if wrong, a minute of battery.
- Ruling: an engine that starts again in Show writes another report — the first
  one is whole until the failure — if wrong, two files are joined by hand.
- Ruling: a name that a spreadsheet would take for a formula gets a `'` before
  it — show files are untrusted — if wrong, a mark too many.
- The tests were written with the code.

# Phase 3, Plan 1: The Locked Show and the Check

**Goal:** nothing changes the show by mistake during the performance, and what
would fail is known before it.

**Spec:** [design](../specs/2026-12-24-fauste-live-design.md) §4.13 and §4.14
(R51–R54).

**Approaches considered:** a lock of its own, apart from the mode (two switches
to remember); a check that runs in the engine (work next to the sound, for
something that only the screen shows); the mode as the lock, and the check as a
pure function that the interface calls. The last one.

## Tasks

- [x] Model: `Notice::Locked`; edits, undo and redo are refused in Show;
      `check` returns the list of `Problem`.
- [x] Engine: `wave::read_whole`, which finds a file that ends before it says.
- [x] Engine process: another show is not opened in Show.
- [x] Interface: what edits is switched off in Show and says why; the page of
      the check, its button with the count, and the notice when Show starts.
- [x] Documentation and pull request.

## Rulings during the work

- Ruling: levels are locked too — a level moved by mistake is heard — if wrong,
  one click goes to Rehearsal and the sound goes on.
- Ruling: what is being typed is kept when the mode changes — the operator wrote
  it before the lock — if wrong, undo.
- Ruling: a file that ends more than 0.1 s before it says is cut — formats leave
  out less than that — if wrong, a warning too many, never a refusal.
- Ruling: the notice of the check can be closed, and comes back with the next
  change to Show — the operator may know of it — if wrong, the button of the bar
  keeps the count.
- The tests of the model were written before its code; those of the engine and
  the interface, with it.

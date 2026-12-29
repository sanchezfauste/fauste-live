# Phase 11, Plan 5: Several Loops

**Goal:** a cue has several loops, and each order leaves one.

**Spec:** [design](../specs/2026-12-29-phase11-shaping-design.md).

## Tasks

- [x] `fl-model`: `Part::loops`, which also reads the only loop of before; `Action::LeaveLoop` says whether it is for all (R147 to R149).
- [x] `fl-engine`: a clip after a loop may have a loop, in the reader, the mixer and `Place`; the director follows which one sounds on every device.
- [x] `fl-app`: the marks and the figures of each loop, in eleven languages (U38).
- [x] Guide, technical documents, README.
- [x] Whole suite, eight simulated hours and a review by the author.

## Rulings during the work

- Ruling: a cue plays up to 16 loops — each one keeps its file open, and a show file may say any number — if wrong, one constant.
- Ruling: with several loops and **At GO**, leaving one by hand keeps the next GO for the rest — what follows must always enter (R149) — if wrong, one condition.
- Ruling: a second order in the same pass does nothing — it is a double press, and one order leaves one loop — if wrong, orders are counted.
- Ruling: a seek after an order for all keeps it, and one for a loop is kept only while that loop is still ahead — an order for one loop is not for another (R148) — if wrong, it is given again.
- Ruling: the first loop takes all the part, as before, and another the longest time that is free — if wrong, the marks are moved.
- Ruling: the projection is told of the last pass of a loop with passes, so a video no longer goes back for an instant at its end — if wrong, one condition.

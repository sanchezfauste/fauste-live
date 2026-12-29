# Phase 11, Plan 2: Moving a Sound

**Goal:** a fade takes a sound from one output to another, and each output has its balance.

**Spec:** [design](../specs/2026-12-29-phase11-shaping-design.md).

## Tasks

- [x] `fl-model`: `Balance`, `Send::balance`, `FadeCue::sends`, `Action::Route` (R139 to R142).
- [x] `fl-engine`: `Way`, `follow_ways`, and where a sound is after a seek, a pause, an edit or a move (R139 to R142).
- [x] `fl-app`: the details of the fade and of the sound, in eleven languages (U37).
- [x] Guide, technical documents, README.
- [x] Whole suite, the eight simulated hours with these fades, and a review by the author.

## Rulings during the work

- Ruling: the director leads the movement in steps of 10 ms and the mixer joins them, instead of a curve in the mixer — several fades of different outputs cross, and the callback does nothing new — if wrong, the curve goes to the mixer.
- Ruling: an edit of a sound that is in a fade no longer ends that fade when the level did not change — it left the sound at its last level without stopping it — if wrong, one comparison.
- Ruling: a fade that names an output starts with the level that its target has there — the operator changes it from what is heard — if wrong, one line.

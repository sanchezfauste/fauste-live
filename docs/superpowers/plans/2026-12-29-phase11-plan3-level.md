# Phase 11, Plan 3: The Level Drawn

**Goal:** points over the waveform change the level inside a cue.

**Spec:** [design](../specs/2026-12-29-phase11-shaping-design.md).

## Tasks

- [x] `fl-model`: `Point`, `Part::points`, `drawn_db`, and turns of a level in one step of undo (R143, R144).
- [x] `fl-engine`: `Cut` applies them, also in each pass of a loop (R144).
- [x] `fl-app`: the page of the waveform, with double click, drag and figures, in eleven languages (U38).
- [x] Guide, technical documents, README.
- [x] Whole suite and a review by the author.

## Rulings during the work

- Ruling: the waveform is drawn as it is heard with the points — the operator sees what they do — if wrong, one factor.
- Ruling: a point never passes its neighbours when it is dragged — their order would change under the pointer — if wrong, they are sorted at the end of the drag.
- Ruling: copying the settings of a cue does not copy its points — they are moments of its own file — if wrong, one more choice.
- Ruling: a double click on a cue that sounds also takes it there in Rehearsal — a click already does, and it is where the operator wants to listen — if wrong, the first click waits.

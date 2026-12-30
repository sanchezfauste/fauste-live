# Phase 8, Plan 6: Several Cues at Once

**Goal:** several cues are selected and changed together, and a row says its loops and its notes.

**Spec:** [design](../specs/2026-12-29-phase8-running-the-list-design.md).

## Tasks

- [x] `fl-model`: `Edit::MoveCues`, `RemoveCues` and `DuplicateCues`, also in the random sequences (R150, R151).
- [x] `fl-app`: `ui/several.rs`, the clicks, the keys, the menu, the details and the small screen (U40); the loops and the notes in the row (U41); in eleven languages.
- [x] Guide, technical documents, README.
- [x] Whole suite and a review by the author.

## Rulings during the work

- Ruling: only cues of the list are selected together, not scenes or buttons — a scene already moves with all it holds — if wrong, `Selected` is a set.
- Ruling: folding a scene takes its cues out of what is selected — nothing unseen is deleted — if wrong, one line.
- Ruling: a fade, a stop, a loop exit, a jump or a group copied with its target acts on the copy — that is why they are copied together — if wrong, its target is chosen again.
- Ruling: the sign of the loops is not shown with **At GO**, whose own sign says that it repeats — if wrong, one condition.

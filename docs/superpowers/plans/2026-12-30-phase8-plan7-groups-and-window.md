# Phase 8, Plan 7: Groups That Are Seen and the Window of a Cue

**Goal:** a group shows what it holds, an audio enters at the level of the others, and a cue is configured in a window.

**Spec:** [running the list](../specs/2026-12-29-phase8-running-the-list-design.md) (R152 to R155, R158, R159, U29, U43, U50) and [the application](../specs/2026-12-24-fauste-live-design.md) (R156, R157, U12, U42, U44 to U49).

## Tasks

- [x] `fl-model`: `group.rs`, the blocks of the groups; `Edit::AddInto`, `Gather`, `PutInto`, `TakeOut` and `MatchNew`; random sequences of groups.
- [x] `fl-app`: the block and the sign of a group in the list, its details, **Group** and **Ungroup**.
- [x] `fl-app`: the level of what enters (`propose.rs`), with its setting.
- [x] `fl-app`: the window of a cue (`part.rs`), without the button of each row.
- [x] `fl-app`: the stops of the faders, the length of a file that does not say it, what was played and of how much.
- [x] `fl-app`: `fader.rs`, the fader of the family (U47).
- [x] `fl-app`: `floating.rs`, the settings and the other pages as windows (U48); the panel in the colours of its cues, with its stop (U49).
- [x] Fades, stops, loop exits and waits: on what they act when they are added, their names, and groups as their target (R158, R159, U29, U50).
- [x] Once more (R160, U51), the menu of a cue (U52) and the cues of a group that are elsewhere (R161).
- [x] Guide, technical documents, README; eleven languages.
- [x] Whole suite and a review by the author.

## Rulings during the work

- Ruling: the block of a group is not saved, but follows from the order of the list — the format of the show does not change and old shows open as they were — if wrong, a field in the group.
- Ruling: groups do not fold — a scene does — if wrong, `folded` keeps cues too. Changed in plan 8 (U56).
- Ruling: the cues of a show that is opened keep their levels — somebody may have chosen 0 dB by ear — if wrong, one press matches all.
- Ruling: a cue whose file is changed is matched only if it is at 0 dB — a level that was chosen is not lost — if wrong, one condition.
- Ruling: a press on the slot of a fader does not take the cap there — a sound that jumps in the show is worse than one more drag — if wrong, one condition.
- Ruling: `fader.rs` stays in this application — Fauste Core has no crate with an interface yet, and the ones of the family differ — if wrong, it moves there.
- Ruling: the buttons of the panel keep their order without empty places — a grid of fixed places would need another format — if wrong, a size for each page.
- Ruling: the windows are not kept between two starts — each one opens where it covers least — if wrong, their places go to the configuration.
- Ruling: a fade of a group takes each cue to the same level — an offset would be another meaning of the same figure — if wrong, a choice in the fade.
- Ruling: when what held two parts of a group apart goes, its cues take the order that is seen; a group that no cue came into is not touched — if wrong, one Undo.
- Ruling: once more goes on in the same voice, with a clip that waits in the mixer, and not in a new one — so chains, groups and fades need no exception — if wrong, the join of R86.
- Ruling: if it is asked for when nothing can be read in time, it begins again a moment late — silence is worse — if wrong, it would end.
- Ruling: an old show is not changed when it is opened — it would change what GO fires — if wrong, one press for each group.
- Ruling: the window is not modal — GO must work — if wrong, nothing.

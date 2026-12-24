# Phase 1, Plan 6: Rehearsal and Show

**Goal:** what the maintainer missed when using the window: play and stop in
each row, and a bar to move in a sound, without adding a way to fail in a show.

**Spec:** [design](../specs/2026-12-24-fauste-live-design.md) §4.8 (R32–R35)
and §7 (U11–U13).

**Approaches considered:** play and seek always available (a click by mistake
sounds in the hall); leaving them for Phase 3 with the rest of the show mode
(rehearsals need them now); a switch between two modes now, with the locking of
the edition still in Phase 3. The maintainer chose the last one.

## Tasks

- [x] Model: `Mode`, `Command::{Play, Seek, SetMode}`, `Action::Seek`,
      `Live::{mode, in_mode, asked}`. Tests: `rehearsal.rs`, `invariants.rs`.
- [x] Engine: `Mix::Release`, `Voice::rising`, the clips of a seek, and a played
      cue prepared before the rest. Tests: `mixer.rs`, `director.rs`.
- [x] The mode in the session, and `play`, `seek` and `mode` in the text
      interface. Tests: `files.rs`, `saving.rs`, `processes.rs`.
- [x] Window: the switch, the buttons of the rows and the seek bar. Tests:
      `screen.rs`.

## Rulings during the work

- Ruling: the engine enforces the mode, not only the window — a window that
  fails must not start a sound — if wrong, a check that is not needed.
- Ruling: another play is ignored by cue, not for any cue — two different
  sounds in a row are meant — if wrong, one sound too many in a rehearsal.
- Ruling: the mode stays when another show is opened — an act may be another
  file — if wrong, one click to go back to Rehearsal.
- Ruling: fade and stop cues are played from their rows too — they are what is
  being tried in a rehearsal — if wrong, buttons that nobody uses.
- Ruling: the sign of the standby cue is now an arrow — the old one was the same
  as that of play — if wrong, another sign.
- Ruling: a click on the bar seeks and a drag does nothing — a slip of the hand
  must not move the sound — if wrong, dragging is added.

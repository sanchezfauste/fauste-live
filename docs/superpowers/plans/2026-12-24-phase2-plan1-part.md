# Phase 2, Plan 1: The Part that Plays

**Goal:** a cue plays a part of its file, with fades and a loop that is left on
request, and all of it is set on the waveform.

**Spec:** [design](../specs/2026-12-24-fauste-live-design.md) §4.9 (R36–R40),
U14.

**Approaches considered:** trims and fades in the mixer (more state on the
callback for no gain); all baked by the reader (a loop could only be left after
what is already read ahead); the reader bakes trims, fades and passes, and the
mixer changes to a second clip, already in memory, at the end of a pass. The
last one: exact, and nothing new to compute on the callback.

## Tasks

- [x] Model: `Part { from_ms, to_ms, fade_in_ms, fade_out_ms, looped }` in
      `AudioCue`, `Loop { from_ms, to_ms, times }`, `Part::plan(length)` which
      drops what is not valid (R39), `CueKind::Leave(LeaveCue)`,
      `Command::LeaveLoop`, `Action::LeaveLoop`.
- [x] Reader: a `Job` with a plan; one pass has an exact number of frames; short
      passes are kept in memory; the clip after the loop is ready from the start.
- [x] Mixer: `Mix::Leave`, the change of clip at the end of a pass, and the old
      one given back.
- [x] Director: the place in the file from the time that has sounded; leaving,
      seeking and moving to another device inside a loop.
- [x] Interface: the waveform on a thread of the window, the page with its marks,
      the button that leaves the loop.
- [x] Documentation and pull request.

## Rulings during the work

- Ruling: the fades of a part are linear — the plainest, and a fade cue has the
  other curve — if wrong, a field is added.
- Ruling: one drag of a mark is one step of undo, sent when it is let go — if
  wrong, the sound of a cue could follow the mark while it moves.
- Ruling: a click on the waveform moves only what sounds — playing from a place
  what does not sound is a new action of the engine — if wrong, two clicks
  instead of one.
- Ruling: the interface reads the file for the waveform — the engine must not
  spend on a drawing — if wrong, the file is read twice.
- The tests of the interface were written with its code, not before.

# Phase 2, Plan 3: The Panel

**Goal:** cues that are fired freely, by a button or a key, without touching the
list.

**Spec:** [design](../specs/2026-12-24-fauste-live-design.md) §4.11 (R47–R49),
U16.

**Approaches considered:** a mark on cues of the list (GO and the standby would
have to avoid them, one by one); a second show file (one more thing to lose); a
list of buttons inside the show, each with its own cue. The last one.

## Tasks

- [x] Model: `Show::panel`, `Button`, `Again`, `Command::Press`, the edits of the
      panel, `panel.ready`; fades and stops reach all the voices of a cue.
- [x] Engine: the first buttons are kept ready, after the list.
- [x] Interface: the panel beside the list, keys, and the details of a button.
- [x] Documentation and pull request.

## Rulings during the work

- Ruling: the panel opens by itself in a show that has one — the operator must
  not look for it — if wrong, a click.
- Ruling: files that are dropped on the window go to the list — the library does
  not say where they fall on every system — if wrong, the panel has its own `+`.
- Ruling: the pencil of a button is seen only in Rehearsal — in the show it is a
  place where a press is lost — if wrong, the menu of the button has it too.
- Ruling: a wait of a cue is kept in the panel and what comes after is not — the
  panel has no order — if wrong, a group does it.
- The tests of the model were written before its code; those of the engine and
  the interface, with it.

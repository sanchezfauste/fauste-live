# Phase 8, plan 2: repeat until GO, and stop the others

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** one GO ends what repeats and brings in the next cue with no gap, and a cue may stop the others (R82 to R87, R92, R93, U26).

**Architecture:** `Live` keeps what enters and after which voice. It reserves the voice of the next cue and
tells the engine with `Action::Join`; the mixer holds that voice until the first one ends and starts it on the
next frame. `Action::Start` with the same voice follows, and is all that is needed when there was no join.

**Spec:** [phase 8](../specs/2026-12-29-phase8-running-the-list-design.md), §3.1, §3.3 and §4.

## Global constraints

- The callback never allocates, frees or locks. One GO never fires two cues.
- Without a join the show goes the same, some hundredths of a second later.

## Review focus

- The end of a file that is not the end of a block, and a file read as it sounds.
- A device, a patch or an edit that changes while a cue waits to enter.
- A stop, a panic, a move and a new start of the cue that repeats, in the last pass.
- The second GO just before and just after the end of the pass.
- A file that does not say how long it is.

## Tasks

- [x] `Then::AtGo`, `Entering`, `Action::Join` and `Action::Unjoin`; tests `r82_…` to `r87_…`.
- [x] `AudioCue::clears`; tests `r92_…`, `r93_…`.
- [x] `Job::repeats`, `Mix::Begin`, `Voice::after`, `join.rs`; tests of the samples.
- [x] The GO, the standby cue, the row, the details, the setting and the report; tests `u26_…`.

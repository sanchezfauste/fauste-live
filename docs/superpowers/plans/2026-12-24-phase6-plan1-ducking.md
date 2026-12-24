# Phase 6, plan 1: ducking

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** a cue lowers the others while it sounds (R55 to R57).

**Architecture:** `fl-model` decides which voices are lowered, after every command, event
and tick, and says it with `Action::Duck`. The mixer multiplies one more ramp, apart from
that of the level and that of the stop, so that no fade knows of it. The director follows
it as it follows the level, to go on with it in a voice that is moved.

**Spec:** [the design](../specs/2026-12-24-fauste-live-design.md), §4.15.

## Review focus

- A cue that starts while another lowers: it must start lowered, not jump.
- A cue that is moved to another moment or device while lowered.
- A panic and a stop of everything: nothing comes back up while it fades out.
- A show made by an earlier version, without the field.
- Two that lower with different depths, that end in any order.

## Tasks

- [x] `Duck { level, down_ms, up_ms }` in `AudioCue`, `Voice::duck`, `Action::Start::duck` and `Action::Duck { voice, to, duration_ms }`; tests `r55_…` to `r57_…` in `fl-model/tests/it/duck.rs`.
- [x] `Mix::Duck` and `Voice::ducked` in the mixer; the director carries it in `start`, `finish_seek` and `continue_on`; tests in `fl-engine/tests/it/duck.rs`.
- [x] The editor of an audio cue, the texts in both languages, and its test.
- [x] The guide in both languages, the technical documents, the roadmap.

## Rulings during the work

- Ruling: it reaches everything, without a list of cues or outputs — the common use is a
  voice over a music, and a list is one more thing to be wrong in a show — if wrong, a
  list is added and an empty one keeps this meaning.

# Phase 8, plan 4: groups in order

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** a group fires its cues one after another, with a crossfade and repetitions (R97 to R100).

**Architecture:** `Chains` keeps a `Round` for each group in order that is going. When nothing of it is
left to be done, a `Turn` fires its next cue or ends it. The model says what a voice crosses with
(`Live::crosses`); the engine knows the lengths, and tells when it is near its end (`Event::Crosses`).

**Spec:** [phase 8](../specs/2026-12-29-phase8-running-the-list-design.md), §3.5.

## Decided here

- A group in order holds no other in order, directly or not, so a show file cannot make it endless. One
  that fires its cues at once may hold one in order. The check says what would never sound.
- Fired again while it goes, it starts over, as a cue does (R9). A cue does not cross with itself.
- Only the files of its next two cues are kept ready, because it may be long.
- After a long stop of the computer it goes on from there, and does not repeat what it missed.

## Review focus

- Cues that are broken, off, without length or removed while the group goes.
- Groups that hold each other, and a round that takes no time.
- The stops, the pause and the panic between two cues and during a crossfade.

## Tasks

- [x] The model: `InOrder`, `Round`, `Command::NextIn`; tests `r97_…` to `r100_…` and the random shows.
- [x] The engine: the length of a clip, and when two cues cross; tests of the samples.
- [x] The details of the group, its row in the strip, the check and the report.

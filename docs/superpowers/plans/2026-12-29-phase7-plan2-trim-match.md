# Phase 7, plan 2: trim silences and match levels

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** two buttons that propose the part and the level of a cue (R73 to R75).

**Architecture:** The rules are pure functions of `fl-model`. The window measures the part that each cue plays,
in the thread of the analysis, and sends one edit with every cue that changes.

**Spec:** [the design](../specs/2026-12-24-fauste-live-design.md), §4.19.

## Global constraints

- The engine never analyses and never waits for the window. A device that controls
  another computer asks for no analysis: the files are not its own.
- Every new text is in every locale file. Every rule has a test with its name.

## Review focus

- A cue with a loop, or with a part chosen by hand: neither gets wider nor loses its loop.
- A cue that changed while it was measured: its measure is thrown away.
- A cue that is already right: no step of undo.
- A whole show with files that cannot be read: the others are done, and it says how many were not.

## Tasks

- [x] `Part::trimmed(&self, sounds: (u32, u32), length_ms: Option<u32>) -> Part`; tests `r73_…`.
- [x] `Level::to_match(lufs, true_peak, target, ceiling) -> Level`; tests `r74_…`.
- [x] `Edit::UpdateCues(Vec<Cue>)`, one step; tests `r75_…`.
- [x] `shapes.rs` measures a span, and keeps it; tests.
- [x] The buttons in the cue, the scene and the menu of the show; `Request::Measure`; texts; tests of the screen.
- [x] Guide.

# Phase 8, plan 1: cues that are off, jumps, and preparing a show

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** a cue can be left out, the list can go to another place, and preparing a show takes fewer steps (R94 to R96, R107 to R113, U29, U30).

**Architecture:** `Cue::off` and `CueKind::GoTo` are part of the show, and the functions of `Show` that walk
the list know where the standby rests. Pasted settings are one `Edit::UpdateCues`. Find is only of the window.

**Spec:** [phase 8](../specs/2026-12-29-phase8-running-the-list-design.md), §3.4, §3.7 and §3.8.

## Global constraints

- Every new text is in every locale file. Every rule has a test with its name.
- A show of an earlier version opens as it was, and an earlier version refuses a new one.

## Review focus

- A circle of jumps, also through cues that are off, and a jump to itself.
- The standby on a cue that an edit turns off, or while a GO waits for its file.
- A cue that is off in the middle of a chain, and at its end.
- Pasting on another kind of cue, and on the same one.
- What is typed to find never reaches the keys of the show.

## Tasks

- [x] `Cue::off`, `Show::rest_at`, `Show::next_after`; `Live` and `Chains`; tests `r94_…` to `r96_…`.
- [x] `GoToCue`, `Show::jump`, `Problem::Circle`; tests `r107_…` to `r110_…`.
- [x] `Edit::Duplicate`, `Cue::with_settings`; tests `r111_…`, `r112_…`.
- [x] The list, the details, the panel and the check; tests `u29_…`, `u30_…`.
- [x] `ui/find.rs`; tests `r113_…`.

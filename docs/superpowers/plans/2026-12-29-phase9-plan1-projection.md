# Phase 9, plan 1: projection

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** pictures, videos and black on a screen, as cues of the list (R114 to R127, U31 to U33).

**Architecture:** the model says what must be on the screen; the engine adds where it is; the host tells it
to a third process, which draws. A video is an audio cue with a picture.

**Spec:** [phase 9](../specs/2026-12-29-phase9-projection-design.md).

## Interfaces

- `fl_model::{StillCue, Picture, Fit, AtEnd, Screen, Shown, Projection, Place}`; `Command::Black`; `Live::{screen, with_still}`.
- `fl_video::{find, is_video, is_picture, probe, Frames, still}`.
- `fl_engine::director::State::screen: ScreenState { serial, fade_ms, shown: Option<ShownState> }`.
- `fl_app::projector::{Order, Told}`, one JSON message each, with the frames of `fl-link`.

## Review focus

- A video that is replaced, stopped, paused or that ends at the same moment as something else.
- Files that lie: no frames, a rate of zero, a length that is not true, one that changes.
- A pipe that is closed or full: the engine never waits.
- The keyboard: a GO is never lost because of the projection.

## Tasks

- [x] Model: kinds, screen, stops, session, check; tests `r114_…` to `r121_…`, `r127_…`, and the random shows.
- [x] `fl-video`, and the silence of the engine; tests with real videos.
- [x] The projection and its supervisor; tests with the real process.
- [x] The interface, in every language; tests `u31_…` to `u33_…`.
- [x] Guide, README, technical documents, packages.

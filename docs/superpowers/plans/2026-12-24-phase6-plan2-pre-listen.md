# Phase 6, plan 2: pre-listen

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** the operator hears a cue in the headphones, and the audience never does (R58 to R60).

**Architecture:** the director keeps it apart from `Live`, which knows nothing of it. It
shares the mixer of the device when the show uses other channels of the same card, since
many cards can be opened only once, and opens a device of its own otherwise. The route is
in `Config`, because the headphones belong to the computer and not to a show.

**Spec:** [the design](../specs/2026-12-24-fauste-live-design.md), §4.16.

## Review focus

- An output of the show without assignment is on the default device: it counts as used.
- A patch that changes while something is listened to.
- The device of the headphones unplugged, and one that opens with another rate.
- A panic with a file still being read.
- Two orders in a row before the first file arrives.

## Tasks

- [x] `Config::listen`, `fl-engine/src/listen.rs`, `Message::Listen`, `State::listening`, `EngineNotice::Listen`; tests in `fl-engine/tests/it/listen.rs`.
- [x] `ToEngine::Listen` and the host.
- [x] The headphones in **Outputs**, the button in the cue and on its waveform, the row in what sounds, the notices; tests in `fl-app/tests/screen.rs`.
- [x] The guide in both languages, the technical documents, the roadmap.

## Rulings during the work

- Ruling: the device opens to listen and closes after it — a wireless one is not held for
  a whole show — if wrong, the first moments of each listening are late.
- Ruling: the same card seen through two audio systems cannot be recognised as one — the
  systems do not say it — if wrong, the guide already tells to try it before the show.

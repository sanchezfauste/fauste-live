# Phase 7, plan 1: waveforms

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** the waveform of what a cue plays is seen wherever the cue is (R71, R72, U20).

**Architecture:** `fc-analysis` of Fauste Core reads a file and keeps the result on disk. `fl-app/src/shapes.rs`
has one thread of low priority in the window, with a list of wanted files that is replaced
whole, the most urgent first. The screen draws from what has arrived.

**Spec:** [the design](../specs/2026-12-24-fauste-live-design.md), §4.19 and U20.

## Global constraints

- The engine never analyses and never waits for the window. A device that controls
  another computer asks for no analysis: the files are not its own.
- Every new text is in every locale file. Every rule has a test with its name.

## Review focus

- A show with hundreds of cues of long files: drawing must not read every stretch in every frame.
- The same file in several cues, whole or with other channels: one reading for each choice of channels.
- A file that cannot be read: the plain bar, no endless retries.
- The show changes while a file is analysed: what is no longer wanted stops.
- Show with something sounding: the analysis waits, and goes on after.

## Tasks

- [x] `fc-analysis` in Fauste Core, with its tests and documents; Live uses its commit until the next release of Core.
- [x] `fl_engine::wave`: `Wave { secs, peaks: Vec<[i8; 3]>, audible, loudness }`, made from an `Envelope`; `between(from, to) -> [i8; 3]`.
- [x] `shapes.rs`: `Subject { file, channels }`, `Shapes::spawn(Cache, …)`, `want(Vec<Subject>, waits: bool)`, `found`; tests of the order, the stop, the wait and the cache.
- [x] `Config::analysis`: `cache_mb` (512, 0 to 65536), `silence_db` (60, 20 to 100), `margin_ms` (20, 0 to 1000), `loudness_db` (16, 6 to 36), `peak_db` (1, 0 to 12).
- [x] The screen: `ui/shape.rs` draws a span in a rectangle, with its columns kept between frames; used by the panel, what sounds, the standby and the page of the part. Tests in `tests/screen.rs`.
- [x] Guide, technical documents, README.

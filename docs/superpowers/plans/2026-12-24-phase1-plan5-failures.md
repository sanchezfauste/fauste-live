# Phase 1, plan 5: provoked failures, load and long run

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** prove, with failures provoked on purpose, that a simple show does not stop.

**Architecture:** the tests drive what exists. New code is only what a test needs to see the sound of the real engine process, and the fix of whatever fails.

**Tech Stack:** the Offline backend, `proptest`, `cargo-fuzz`.

**Spec:** `docs/superpowers/specs/2026-12-24-fauste-live-design.md`, §9, §10.

## Global Constraints

- The suite needs no sound card or display and stays under two minutes per system. What takes longer is `#[ignore]` and has its command in `docs/technical/testing.md`.
- Nothing that only a test uses is reachable from the window.

## Review Focus

- A disk that hangs while two long cues sound: only the cue of that disk goes silent.
- A file cut or changed while it sounds: that cue ends, the rest goes on.
- The folder of the show becomes read-only in the middle of a show: a notice, a copy, and GO is not affected.
- Hours of GOs: memory and open files do not grow.
- More cues at once than `engine.max_voices`: the operator is told.

## Task 1: The sound of the process while the interface falls

- [ ] `FAUSTE_LIVE_BACKEND=record` in `audio.rs`: the null device, which also writes what it plays to `FAUSTE_LIVE_RECORD`, from a thread that is not the callback.
- [ ] Test `p3_the_sound_is_the_same_with_the_interface_killed`: a file whose samples count; the interface is killed, frozen and replaced; the recording has every sample once and in order.

## Task 2: Files that fail

- [ ] Tests in `fl-engine/tests/it/files.rs`: cut while it sounds; damaged in the middle; a decoder that panics; a file that does not answer.
- [ ] A file that does not answer holds no other: each long file that sounds is read on its own thread, if the test shows that they share one.

## Task 3: Saving that fails

- [ ] Test on Unix with a folder that becomes read-only, through the whole process: notice, copy, and a GO that sounds.
- [ ] A full disk takes the same path as any error of writing. Test on Linux with `/dev/full` where the writer allows it.

## Task 4: Load and long run

- [ ] Test `sixty_four_voices_on_four_outputs_lose_nothing`: sample by sample, on the Offline backend.
- [ ] Example `load`: 64 long voices on a real device for a time; prints empty blocks, underruns and the slowest block. Measured on this computer.
- [ ] Test `hours_of_a_show`: random GOs, fades, stops, edits, lost devices in simulated time. Ten minutes in the suite, eight hours with `--ignored`. No voice, clip or thread is left at the end.

## Task 5: Untrusted data

- [ ] `fuzz/` with `show_file` and `link_message`, their seeds, a nightly workflow and a check in CI that they build, as in Fauste Player.

## Task 6: Documentation, pull request

- [ ] `docs/technical/testing.md`, README (roadmap, what is pending), `CLAUDE.md` commands, spec §10 if a ruling changes it.

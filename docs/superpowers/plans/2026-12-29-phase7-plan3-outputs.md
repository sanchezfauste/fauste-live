# Phase 7, plan 3: end warning, meters, level and tone of the outputs

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** the operator sees the end come, sees what is too loud, and sets and tries each output (R76, R77, U21, U22).

**Architecture:** The patch keeps the level of each output and the director puts it in the pan of each voice,
which moves with a ramp already. The tone is a clip made in memory, outside of the show, as the
pre-listen. The meters keep their peaks in the window.

**Spec:** [the design](../specs/2026-12-24-fauste-live-design.md), §4.20, U21 and U22.

## Global constraints

- The engine never analyses and never waits for the window. A device that controls
  another computer asks for no analysis: the files are not its own.
- Every new text is in every locale file. Every rule has a test with its name.

## Review focus

- A patch of an earlier version: it opens, with every output at 0 dB.
- An output with no device that is turned down: the level stays when it is assigned, and after its device is lost.
- A tone when the device is lost, on stop all, on panic, and on going to Show.
- A cue in a loop with no end, one shorter than the warning, and one of unknown length.
- A phone: the meters fit.

## Tasks

- [ ] `Patch::level(output)`, `Patch::set_level`; the old format is read; tests `r76_…` in the model.
- [ ] The director: the level in `pan`, with no new clip nor device; tests in the engine.
- [ ] `tone.rs` and `ToEngine::Tone(OutputId)`; `output.tone_db` (18, 0 to 60), `output.tone_ms` (1000, 100 to 10000); tests `r77_…`.
- [ ] Outputs page: level and **Try**; texts; tests.
- [ ] `interface.end_warning_secs` (10, 0 to 300) and `interface.peak_hold_ms` (2000, 0 to 60000); the warning and the meters; tests `u21_…`, `u22_…`.
- [ ] The long run of the engine; guide.

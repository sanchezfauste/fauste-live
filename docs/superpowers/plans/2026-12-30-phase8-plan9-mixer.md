# Phase 8, Plan 9: The Mixer

**Goal:** the outputs are mixed as in a desk, on the screen or with the faders of a controller.

**Spec:** [the application](../specs/2026-12-24-fauste-live-design.md) (R162 to R164, U57).

## Tasks

- [x] `fl-model`: the mute of an output, the law of the faders, a controller that takes the level when it passes by it, and the check.
- [x] `fl-engine`, `fl-link`: a change of one strip, which does not touch the others.
- [x] `fl-control`, `fl-app`: the addresses of OSC, and the controllers that are taught.
- [x] `fl-app`: the window, the upright fader and meter, and the sign of a muted output.
- [x] Guide, technical documents; eleven languages.
- [x] Whole suite and a review by the author.

## Rulings during the work

- Ruling: a mute stays after closing — a show that comes back after a failure must sound as it did — if wrong, one field that is not saved.
- Ruling: there is no solo — in a performance it silences the rest by mistake — if wrong, one more `Strip`.
- Ruling: there is no general fader over all the outputs — they may be of different devices, and the operator has the stops — if wrong, a level more in the patch.
- Ruling: a controller waits until it passes by the level, and OSC does not — who sends OSC says a value, and a fader of a controller says where it is — if wrong, `Strip::Travel` for `fader` too.
- Ruling: nothing is sent back to controllers with motors or lights — it needs the outputs of MIDI and a map for each one — if wrong, another plan.
- Ruling: a device that controls another computer has no mixer — its orders are only those of the show (R67) — if wrong, one more order.

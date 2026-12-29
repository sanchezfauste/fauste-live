# Phase 8, plan 5: times of the day

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** a cue is fired at a time of the day, in Show, and the operator sees it coming (R101 to R106).

**Architecture:** `fl-model::clock` keeps account of the times and is told what the clock says
(`Live::clock`), so that every jump of it can be tested. The director asks the clock on each look. What
the operator accepted is kept with the session, which a normal end leaves without it.

**Spec:** [phase 8](../specs/2026-12-29-phase8-running-the-list-design.md), §3.6.

## Decided here

- A time is late when the clock says so. It is fired up to `clock.late_ms` late, whatever the reason, and
  never later.
- After a failure they go on only if the clock was followed in the last three hours. An older session is
  not a failure of this show, and it asks again.
- The file of the next cue with a time is always kept ready.

## Review focus

- The clock goes back or ahead, midnight, and a computer that slept.
- A failure right before a time, right after it, and with one that was cancelled.
- A GO at the same moment as the clock, and one that already asked for the cue.
- The stops while a cue that is late still loads.

## Tasks

- [x] `Times`, `Live::clock` and the commands; tests `r101_…` to `r106_…` and the random shows.
- [x] The director, the session and the clock of the computer.
- [x] The details, the row, the strip, the notices, the settings and the report; tests `u28_…`.
- [x] Rule 6 of `CLAUDE.md` and R14 say the exception.

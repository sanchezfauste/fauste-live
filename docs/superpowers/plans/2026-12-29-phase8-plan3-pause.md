# Phase 8, plan 3: pause

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** one cue, or everything, waits where it is and goes on from there (R88 to R91, U27).

**Architecture:** `Voice::paused` and the entries of `Chains` say since when they wait; going on makes what
was waiting as late as that. The mixer fades the voice and then reads no more of its file. The director
moves the fades that it follows by the same time.

**Spec:** [phase 8](../specs/2026-12-29-phase8-running-the-list-design.md), §3.2, §4 and §5.

## Global constraints

- Only the operator makes something go on. The stops and the panic always work.
- The control never takes the place of GO or of a stop.

## Review focus

- A cue that ends during the fade of the pause, and what follows it or enters after it.
- A device, a move to another moment and a fade while it is paused.
- A GO while everything is paused, also with a cue that repeats.
- A panel that already used the key P.
- A phone, where there is little room.

## Tasks

- [x] The commands, `Chains::pause` and `Chains::resume`; tests `r88_…` to `r90_…`.
- [x] `Mix::Pause`, `Mix::Resume` and the director; tests of the samples.
- [x] MIDI, OSC, the remote control, the text interface and the report.
- [x] The control, its key, the strip, the notice and the setting; tests `u27_…`.

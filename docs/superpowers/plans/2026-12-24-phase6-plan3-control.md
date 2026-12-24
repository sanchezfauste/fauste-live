# Phase 6, plan 3: control by MIDI and OSC

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** a pedal, a pad or another program fires the show (R61 to R65).

**Architecture:** the crate `fl-control` turns messages into orders on threads of its own,
in the engine process, so that a pedal works with the window closed. The host gives them
to the engine as commands of the operator. The bindings are in `Config`, because the
controller belongs to the computer.

**Tech stack:** `midir` for MIDI (MIT), `rosc` for OSC (MIT or Apache-2.0).

**Spec:** [the design](../specs/2026-12-24-fauste-live-design.md), §4.17.

## Review focus

- A pedal that sends 127 at every press and never 0, and one that sweeps from 0 to 127.
- A GO that waits while the host is busy.
- A datagram made to break the decoder: nested, cut short, very long.
- An input unplugged and plugged again with another identity.
- The window that closes while it waits for a message to learn.

## Tasks

- [x] `ControlConfig`, `Trigger`, `ControlAction`, `Binding` in `fl-model`.
- [x] `fl-control`: the presses of MIDI, the addresses of OSC, the thread that looks after both; tests with inputs of the test and real datagrams.
- [x] The host: orders to commands, learning, state and notices; a test with the real processes.
- [x] The settings page, the notices, the texts; tests in `fl-app/tests/screen.rs`.
- [x] The guide in both languages, the technical page, the fuzz target, the roadmap.

## Rulings during the work

- Ruling: it listens to every MIDI input — a list to choose from is one more thing to be
  wrong when a controller changes of socket — if wrong, a choice is added.
- Ruling: the sibling application that reads MIDI has its own code for it — sharing it
  asks for a change there, which the maintainer decides — if wrong, it moves to the core.
- Ruling: not on Android yet — the remote of plan 4 is what a phone needs — if wrong, the
  crate already builds there, without MIDI.
- Ruling: a window that loses its engine stops waiting for the press to learn — the new
  engine does not know that it was asked for, and would fire it — if wrong, the operator
  presses the button again.
- Ruling: final review by the author, without a fresh reviewer.

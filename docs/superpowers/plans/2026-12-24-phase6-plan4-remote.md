# Phase 6, plan 4: control from another device

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** a phone on stage controls the show of the computer (R66 to R70).

**Architecture:** the engine process listens on TCP, in `fl-link/src/remote/`, with the
messages that the window already understands and the same rule for a slow reader: only the
last state matters. The device shows the same `Screen`, locked. The window keeps its own
engine and screen underneath, so that going back is immediate.

**Tech stack:** `snow` (the Noise protocol; MIT or Apache-2.0) and `if-addrs` (MIT or BSD).

**Spec:** [the design](../specs/2026-12-24-fauste-live-design.md), §4.18.

## How the age of an order is known

The computer sends a numbered beat every 250 ms and remembers when. An order says after
which beat it was pressed and how long after it, on the clock of the device. The beat
arrived after it was sent, so the order is at most `now - (sent + after)` old. The delay
of the network can only make it look older, never newer.

## Review focus

- A GO held by the network while the connection stays alive.
- Somebody without the code: connections that say nothing, that say too much, a captured
  greeting sent again.
- Orders that a device should not send: editing, the mode.
- A device whose screen is off, with the show changing thirty times a second.
- The port busy, the computer that changes of address, a new code with devices connected.

## Tasks

- [x] The code, the encrypted channel, the server and the client; tests with real sockets.
- [x] The host: what the devices see, their orders, notices, the code; a test with the real processes.
- [x] The window: choosing, the locked screen, coming back by itself; tests of the screen.
- [x] Android: the permission; tried on the emulator.
- [x] Guide in both languages, technical pages, fuzzing, roadmap.

## Rulings during the work

- Ruling: a code of 80 bits in place of a short number — a short one needs an exchange that
  resists guessing, which has no library as proven — if wrong, the code is long to type
  once.
- Ruling: the address is typed, and the computer is not looked for in the network — that
  needs one more library and a permission on Android — if wrong, it is added over this.
- Ruling: both sides must have the same version, as the two processes do.
- Ruling: the mode is not changed from the device — what is on stage must not open the show
  for editing — if wrong, it is one more order.
- Ruling: while it controls another computer, the engine of the device stays open and
  silent under it — going back is immediate, and one that closes and starts again is one more
  thing to fail — if wrong, it spends a little memory.
- Ruling: a lost device says that it does not know what sounds, in place of the empty list
  of an engine that fell — found on the emulator, where it said that nothing sounded.
- Ruling: final review by the author, without a fresh reviewer.

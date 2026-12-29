# Phase 10, Plan 1: Messages to Other Devices

**Goal:** a GO sends a MIDI or OSC message to another device.

**Spec:** [design](../specs/2026-12-29-phase10-messages-design.md).

**Not merged before 0.2.0 is published**, so that version goes out as it was proved.

## Tasks

- [x] `fl-model`: `message.rs`, the cue, its destinations, `way()` and the check (R128 to R131, R134, R136).
- [x] `fl-engine`: the queue, without waiting (R131).
- [x] `fl-control`: `outlet.rs` (R131, R132, R134, R135).
- [x] `fl-app`: the host, the notices, the report and the real process (R131, R135).
- [x] The window: adding, the details, **Send now**, the settings, the list; texts in eleven languages (U34, U35).
- [x] Guide, technical documents, README, spec and pictures if they change.
- [x] Whole suite, long run and a review by the author.
- [ ] Pull request, CI green, and merged once 0.2.0 is out.

## Rulings during the work

- Ruling: `Outgoing` and `Unsent` are in `fl-model` — so that `fl-control` does not need the
  engine — if wrong, they move.
- Ruling: the format of the show goes to 3 — 0.2.0 would take a message for damage, and its
  explanation must be that the show is newer — if wrong, 0.2.0 does not open shows of the next
  version that have no messages.
- Ruling: a new name for a destination changes the cues of the show that is open, if it can be
  edited — without it, renaming breaks them all — if wrong, one step of undo.
- Ruling: a destination that is the address of this computer on the network, and not
  `127.0.0.1`, is not recognised as this same application (R134) — the addresses change, and
  the protection against two GO still holds — if wrong, a show can fire itself.
- Ruling: two equal MIDI devices have the same name, and the first one is used — Linux only
  tells them apart by numbers that change — if wrong, a message goes to the other one.

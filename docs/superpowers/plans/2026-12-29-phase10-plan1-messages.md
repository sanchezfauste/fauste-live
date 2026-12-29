# Phase 10, Plan 1: Messages to Other Devices

**Goal:** a GO sends a MIDI or OSC message to another device.

**Spec:** [design](../specs/2026-12-29-phase10-messages-design.md).

**Not merged before 0.2.0 is published**, so that version goes out as it was proved.

## Tasks

- [ ] `fl-model`: `message.rs`, the cue, its destinations, `way()` and the check (R128 to R131, R134, R136).
- [ ] `fl-engine`: the queue, without waiting (R131).
- [ ] `fl-control`: `outlet.rs` (R131, R132, R134, R135).
- [ ] `fl-app`: the host, the notices, the report and the real process (R131, R135).
- [ ] The window: adding, the details, **Send now**, the settings, the list; texts in eleven languages (U34, U35).
- [ ] Guide, technical documents, README, spec and pictures if they change.
- [ ] Whole suite, long run, review, pull request, CI green.

## Rulings during the work

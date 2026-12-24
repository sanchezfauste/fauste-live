# Phase 4, Plan 3: The Long Run, and the Delay on Screen

**Goal:** anyone can prove a computer for a show with one command, and the operator
sees what their device adds to GO.

**Spec:** [design](../specs/2026-12-24-fauste-live-design.md) §8 (L2, L3) and §10.

## Tasks

- [x] `soak`: hours of a show on a real device, in silence, with a verdict.
- [x] What the measurements share, in `examples/common`.
- [x] The delay of each device in *Outputs*, with a warning.
- [ ] Two hours on Linux, Windows and macOS, and `go_latency` on a direct output of each.
      They need those computers.

## Rulings during the work

- Found: L2 and L3 asked for the delay on screen since Phase 1, and it was not there. It
  was seen because the same computer measured 31 ms in the afternoon and 75 ms at night.
- Ruling: the warning is in *Outputs*, not in the notices — nothing fails, and a strip
  that is always amber is not read — if wrong, one more line in the check.
- Ruling: a device that says that it adds 5 seconds or more is not believed — Fauste Core
  tells that a measurement may be wrong after an underrun — if wrong, a number.

## What version 1.0 still asks for

- [ ] The measurements above.
- [ ] The packages installed by hand and playing on the three systems.
- [ ] A rehearsal with a real show and a real operator.
- [ ] Certificates to sign the installers, or the decision to go without them.

# Phase 2, Plan 2: Waits and Chains

**Goal:** a cue may wait, fire the next one from its start or its end, and fire
several at once, and the operator sees and can cancel all that is to come.

**Spec:** [design](../specs/2026-12-24-fauste-live-design.md) §4.10 (R41–R46),
U15.

**Approaches considered:** a timer for each cue inside the engine (the rules
would leave the model, where they are tested without a clock); a plan of the
whole chain made at GO (an edit in rehearsal would not be followed); a short
account of what is pending in the model, which looks at the list when each
moment comes. The last one.

## Tasks

- [x] Model: `Cue::{wait_ms, then}`, the kinds `Wait` and `Group`,
      `chain::Chains`, `Live::{tick, timers, coming, next_due}`.
- [x] Director: what is due, the files that a chain will need, `State::timers`,
      and a thread that wakes at the next moment.
- [x] Interface: waits in the strip with a button to cancel, the signs in the
      rows, the fields of a chain and of a group.
- [x] Documentation and pull request.

## Rulings during the work

- Ruling: neither the chain of a group nor the standby stops at what the group
  fires — its cues are usually right under it, and GO would fire them twice —
  if wrong, a cue that is wanted twice needs a copy.
- Ruling: a group fires what comes after it when the last of its cues ends by
  itself, even if another one was stopped before — if wrong, one more condition.
- Ruling: moments count from when they were due, not from when they were
  attended to — a long chain does not fall behind — if wrong, none.
- Ruling: a stop cue discards what other chains hold and not its own — "stop
  everything, then play this" is a chain — if wrong, a field.
- Ruling: a follow starts up to some 10 ms after the end, because the end is
  seen by the director — a join without a gap is what a loop is for — if wrong,
  the mixer has to hold the next clip.
- The tests of the model were written before its code; those of the engine and
  the interface, with it.

# Phase 5, Plan 1: The Small Screen

**Goal:** the whole program can be used with the fingers on a phone, and nothing in it
assumes a desktop.

**Spec:** [design](../specs/2026-12-24-fauste-live-design.md) §3.4, §7 (U17 to U19).

**Approaches considered:** another interface for the phone; the same one, with the parts
arranged in another way. The second one: one set of rules, texts and tests.

## Tasks

- [x] `compact.rs`: the layout by the size of the screen, its bar and its menus (U17).
- [x] The bar of the selected row, and the details in the place of the list (U18).
- [x] Sizes for fingers, and what acts when the finger is lifted (U19).
- [x] `fl_store::shelf`: the shows that the application keeps, and what is brought (N5, N6).
- [x] `ui/system.rs`: what the window asks of the system, behind one trait.
- [x] `outside.rs`: what the engine tells who holds it, and what it is told (N2, N4).

## Rulings during the work

- Ruling: the engine runs in a process of its own also on Android, and not in that of the
  activity as §3.2 said — the window can fall there too, and the reason for two
  processes is the same — if wrong, both in one, with the same messages.
- Ruling: on a narrow window of a computer the small layout is also used — a window may
  be made narrow, and there was a size where the parts did not fit — if wrong, a
  minimum size.
- Ruling: the lists do not bounce at their end — what is touched must not move by
  itself — if wrong, one line of the theme.
- Ruling: when an engine falls and another one takes its place, a notice stays until it
  is read, on every system — the notice of before lasted less than a second — if wrong,
  one more notice.

# Phase 8, Plan 8: Times in Columns, Cards and Pages

**Goal:** the operator sees at a glance what waits, what runs and what comes, and a show is a file that opens.

**Spec:** [the application](../specs/2026-12-24-fauste-live-design.md) (S8, R80, U53 to U55).

## Tasks

- [x] `fl-store`, `fl-link`, `fl-app`, packages: `.fshow`, those of earlier versions, and a show that starts the application (S8).
- [x] `fl-model`, `fl-engine`: what waits says what it comes after; `fl-app`: `clocks.rs` and the columns (U53).
- [x] `fl-app`: `cards.rs`, the column of what sounds, the strip of the outputs and the window of the details (U55).
- [x] `fl-app`: the pages always seen, their keys and their deletion (U54).
- [x] `fl-app`: groups that fold (U56).
- [x] Guide, technical documents; eleven languages.
- [x] Whole suite and a review by the author.

## Rulings during the work

- Ruling: macOS does not open a show with the application yet — the window library does not pass on that event, and a package that promises it would only start the application — if wrong, an event of the system in `fl-app`.
- Ruling: a show that is opened from the system has the limits of the menu: neither in Show nor while something sounds — a double click by mistake must not stop a show — if wrong, a question.
- Ruling: of two shows that are asked for at once, the last one stays — the first may take longer to read — if wrong, nothing.
- Ruling: below 1260 points the strip stays under the list — list, details and column do not fit — if wrong, one constant.
- Ruling: inside the bar goes what has passed, and the card keeps what is left, large — the end is what the operator waits for — if wrong, one text.

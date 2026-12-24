# Phase 4, Plan 2: The Guide and the Website

**Goal:** an operator who has never seen the program prepares a show with the guide,
and the website leads there.

**Spec:** [design](../specs/2026-12-24-fauste-live-design.md) §11.

**Approaches considered:** the scripts of the website of Fauste Player (made for
eleven languages, stores and pictures taken in each build: some 2300 lines); its
template and its style with a small builder. The second one.

## Tasks

- [x] The guide in English and in Spanish.
- [x] The landing page in both, with the look of Fauste Player and the family block.
- [x] The builder, which refuses missing texts, uneven translations and broken links.
- [x] The workflow, new pictures of the window, documentation and pull request.

## Rulings during the work

- Ruling: the guide and the page are in the two languages of the window, and change in
  the same pull request — a third would be a language that the window does not have —
  if wrong, one more folder.
- Ruling: the site is published with a release or by hand, not with each push — before
  a release it would offer what cannot be downloaded — if wrong, one line.
- Ruling: the choice of language is a link, and nothing changes the page by itself —
  with two languages a menu is more than what is needed — if wrong, the script of
  Fauste Player.
- Ruling: the pictures are taken by hand — two of them — if wrong, a script.

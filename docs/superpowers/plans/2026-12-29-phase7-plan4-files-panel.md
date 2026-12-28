# Phase 7, plan 4: files that change, and the panel

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** a file changed by another program is taken, and the panel has pages, a width and takes files (R78 to R81, U23, U24).

**Architecture:** The thread of `files.rs` compares size and time. The director forgets what it had prepared of
a changed file, in Rehearsal. The page is a field of the button. The place of a drop is that of
the pointer after it, because the systems do not give it during the drag.

**Spec:** [the design](../specs/2026-12-24-fauste-live-design.md), §4.21, §4.22, U23 and U24.

## Global constraints

- The engine never analyses and never waits for the window. A device that controls
  another computer asks for no analysis: the files are not its own.
- Every new text is in every locale file. Every rule has a test with its name.

## Review focus

- A file that is still being written by an editor: it is not taken half way.
- A changed file whose cue sounds, or is on standby in Show.
- A show of an earlier version with no pages.
- The page that is seen loses its last button, by an edit or an undo.
- A saved width in a window that is now narrower.

## Tasks

- [ ] `files.rs`: size and time of each file at each look, taken when two looks agree; `FileInfo::stamp`; tests.
- [ ] `Director::file_changed`; tests `r79_…`.
- [ ] `Button::page`, `Edit::UpdateButton { page }`, `Edit::RenamePage`, `Show::pages()`; tests `r80_…`.
- [ ] The pages in the panel and its editor; tests `r80_…`, `r81_…`.
- [ ] Dropping on the panel, and the border that moves; tests `u23_…`, `u24_…`.
- [ ] Guide and technical documents.

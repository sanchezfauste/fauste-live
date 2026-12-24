# Phase 1, plan 4: the interface

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** an operator prepares and runs a simple show from a window, without the text interface.

**Architecture:** the window is another interface of the link: it draws what the engine sends and sends what the operator does. `Screen` holds what is known and draws it, without processes or sockets, so the tests drive it. `Window` joins it to the connection and to the window library.

**Tech Stack:** egui and eframe 0.38, egui_kittest, rfd, fluent-bundle, egui-phosphor.

**Spec:** `docs/superpowers/specs/2026-12-24-fauste-live-design.md`, §3.2, §4, §7.

## Global Constraints

- U1 to U8. The interface never waits for files or devices (U4).
- Every text is a Fluent message, in `en-US` and `es-ES`.
- Every control has a name for assistive technology (U5).
- The colours, the fonts and the square corners are those of Fauste Player.

## Review Focus

- A held Space, or Space while a text field has the focus: one GO, or none.
- A notice while the operator is about to click: nothing moves (U6).
- The engine dies or closes while a dialog is open: the window says so and never freezes.
- A show with a thousand cues: only what is seen is drawn.
- A cue that is deleted, or changed by an undo, while it is being edited: the editor does not write it back.

## Task 1: What the window needs from the engine

- [x] `Command::StopCue(CueId)`: fades one sounding cue in `stop.fade_ms`; again, it cuts (R31).
- [x] `Config.interface` gets `language` (empty: that of the system) and `keys { go, stop, next, previous }`; `load_config` accepts texts; `save_config`.
- [x] `ToEngine::SetConfig` is applied at once, except what a device takes when it opens, and saved. `ToInterface::Config` says the one in use.
- [x] `Hello` says its `Kind` (`Window` or `Text`), and the engine starts again one of the same kind.
- [x] `ToInterface::Files`: how long each file is, or why it cannot be read, looked at one by one on a thread of the engine process.

## Task 2: The screen

- [x] `ui/theme.rs`, `ui/i18n.rs` with its tests of the texts, `ui/keys.rs`.
- [x] `ui/view.rs`: what is known, and what follows from it: rows with folded scenes, notices by gravity.
- [x] `ui/screen.rs` with `controls`, `notices`, `list`, `sounding`, `editor`, `outputs`, `settings`, `about`.
- [x] Tests with `egui_kittest`, with the number of their rule.

## Task 3: The window

- [x] `ui/window.rs`: the connection on a thread, the dialogs, dropped files, closing (P5), coming to the front (P4), a dead engine (P6).
- [x] `fauste-live` opens the window; `console` stays for tests and terminals.
- [x] The icon, its sizes and the script that makes them.

## Task 4: Look, documentation, pull request

- [x] The window seen on a real display, in both languages, with a real sound card.
- [x] README with its picture, `docs/technical/interface.md`, `CLAUDE.md`, `NOTICE` (Inter, Phosphor).

## Rulings during the work

- **Pages take the place of the list** instead of opening windows, and menus open over the text of the standby cue, so nothing covers GO or the stops (U3). Cost: the list is not seen while the outputs are changed.
- **GO and the stops act on the press**, not on the release. Cost if wrong: a press cannot be taken back by moving away.
- **Escape closes an open menu first**, as it leaves a text field first. Cost: with a menu open, stopping by keyboard takes one more press.
- **The details open after the time of a double click**, because a test showed the second click landing on them.
- **What is written in a field is kept when it is left**, also with Escape. Undo takes it back.
- **Turning a level is one undo step** (R16, `edit.merge_ms`). Without it, one drag filled the undo list.
- **Without an engine, commands are dropped.** Cost: the operator repeats them.
- **The display is not waited for** (no vsync), so that a key is attended to at once. Cost if wrong: tearing.
- **A window that panics says no goodbye.** Closing it badly on a real display showed that the engine took the fall for a goodbye, and left the show without a window.
- **A file that can be read again stops being broken at once.** Seen on a real display: the notice stayed when the standby had moved on.

- **Found by the review of the branch, each with a test that failed first:** Delete removed the selected cue also when another page hid the list; a key that was being chosen when the closing question came was still taken; closing lost what was being typed.

## Seen and not seen

Seen on a virtual display on Linux, in both languages, and in English with a real sound card: GO, stops, standby, details, a missing file, closing with sound, a window that dies. Not seen by hand: file dialogs, files dropped from a file manager, a computer with its graphics card, Windows and macOS. The review was made by the author of the code.

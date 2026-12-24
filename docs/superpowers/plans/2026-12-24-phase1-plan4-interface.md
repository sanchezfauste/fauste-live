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

- [ ] `Command::StopCue(CueId)`: fades one sounding cue in `stop.fade_ms`; again, it cuts (R31).
- [ ] `Config.interface` gets `language` (empty: that of the system) and `keys { go, stop, next, previous }`; `load_config` accepts texts; `save_config`.
- [ ] `ToEngine::SetConfig` is applied at once, except what a device takes when it opens, and saved. `ToInterface::Config` says the one in use.
- [ ] `Hello` says its `Kind` (`Window` or `Text`), and the engine starts again one of the same kind.
- [ ] `ToInterface::Files`: how long each file is, or why it cannot be read, looked at one by one on a thread of the engine process.

## Task 2: The screen

- [ ] `ui/theme.rs`, `ui/i18n.rs` with its tests of the texts, `ui/keys.rs`.
- [ ] `ui/view.rs`: what is known, and what follows from it: rows with folded scenes, notices by gravity.
- [ ] `ui/screen.rs` with `controls`, `notices`, `list`, `sounding`, `editor`, `outputs`, `settings`, `about`.
- [ ] Tests with `egui_kittest`, with the number of their rule.

## Task 3: The window

- [ ] `ui/window.rs`: the connection on a thread, the dialogs, dropped files, closing (P5), coming to the front (P4), a dead engine (P6).
- [ ] `fauste-live` opens the window; `console` stays for tests and terminals.
- [ ] The icon, its sizes and the script that makes them.

## Task 4: Look, documentation, pull request

- [ ] The window seen on a real display, in both languages, with a real sound card.
- [ ] README with its picture, `docs/technical/interface.md`, `CLAUDE.md`, `NOTICE` (Inter, Phosphor).

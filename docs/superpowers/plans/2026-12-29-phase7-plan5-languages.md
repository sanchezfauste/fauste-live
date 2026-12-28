# Phase 7, plan 5: languages, guide and pictures

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** the interface and the website in the languages of the family, and every document up to date.

**Architecture:** One file for each language, translated with AI from `en-US` and marked so, as in Fauste Player.

**Spec:** [the design](../specs/2026-12-24-fauste-live-design.md), §11.

## Global constraints

- The engine never analyses and never waits for the window. A device that controls
  another computer asks for no analysis: the files are not its own.
- Every new text is in every locale file. Every rule has a test with its name.

## Review focus

- A language with more plurals than English.
- Texts that are longer than the space of GO, the stops and the bar.
- The names of the family: the same everywhere.

## Tasks

- [ ] `ca-ES`, `de-DE`, `eu-ES`, `fr-FR`, `gl-ES`, `it-IT`, `nl-NL`, `pl-PL`, `pt-PT` in `locales/`; the tests of the texts run for all.
- [ ] The landing page and the privacy policy in the same languages.
- [ ] New pictures from the scripted scene; the guide in Spanish made again.
- [ ] README, roadmap, spec status.

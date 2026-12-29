# Phase 11 — The cue list on paper, and the shape of a sound

- **Date:** 2026-12-29
- **Status:** Approved by the maintainer on 2026-12-29, who chose the five functions and asked for the recommended option of each, without stopping. What was decided on their behalf is in §7
- **Related:** the [design spec](2026-12-24-fauste-live-design.md), whose rules stay in force; [projection](2026-12-29-phase9-projection-design.md)

## 1. Why

A comparison with what operators find in other programs left five things that this one lacked and that serve an ordinary show: the list on paper, a sound that moves from one place to another, a level that follows the scene inside one cue, words on the screen, and music that waits in more than one place.

**What would make it a failure:** a sound that jumps, a GO whose effect cannot be foreseen from the screen, or more work for the callback.

## 2. Goals and what stays out

1. The list as a page that prints, or as a table.
2. Fades of the level into each output, and the balance of a cue into each one.
3. The level drawn over the waveform.
4. Texts on the screen.
5. Several loops in a cue.

Out: changes of speed or pitch, timecode, plugins, live inputs, lights without a desk, scripts, texts over a picture or a video, and fades with a drawn curve.

## 3. Approaches

**The list on paper.** *Printing from the program* needs a printing library for each system. *A PDF* needs another, with its own fonts. *A page for the browser (chosen)* prints and makes a PDF on every system, adds no dependency, and stands alone in one file. The same data is a table for a spreadsheet.

**Moving a sound.** *A new kind of cue* would be a second way of fading. *One fade for each output* needs several cues for one movement. *The fade cue also says the level into each output (chosen)*: one row, one time.

**The level inside a cue.** *Automation in the mixer* adds work and orders to the callback. *In the reader, by the place in the file (chosen)*, where the fades of the part already are: it is the same after a seek, in each pass of a loop and on every device.

**Texts.** *A picture made by the program and kept with the show* goes stale. *Drawn by the projection (chosen)*: a text is sharp on any screen and is changed in the cue.

**Several loops.** *A cue for each part, joined* already works and needs a row for each one. *A list of loops in the part (chosen)*: what follows a loop may have another, so the mixer does again what it already does.

## 4. Rules

### 4.1 The list on paper

- **R137** The list can be saved as a page or as a table: every scene and cue, and then the panel by pages, in their order, with the number or the key, the name, the kind, how long it is, where it sounds or what it acts on, what is before and after it, its file and its notes. A cue that is off says so.
- **R138** The page is one file, with nothing from the network, and what the show says in it is always text. It is done in Rehearsal only, because it opens another program over the window.

### 4.2 Moving a sound

- **R139** A fade cue changes the level of its target, its level into some outputs, or both, in the same time. An output that it does not name stays as it is.
- **R140** It can reach an output where the target did not sound, which enters from silence. With the equal power curve, a sound that goes from one output to another keeps its strength on the way.
- **R141** Each output of a cue has a balance between left and right, which only lowers the other side. An output of one channel has none.
- **R142** A change of the level of an output, of the patch or of the place in the file while it moves is heard at once, and the movement goes on. A pause stops the movement and going on resumes it.

### 4.3 The level drawn

- **R143** A cue may have points, each with a moment of the file and a level from silence to 0 dB. Between two of them the level is a straight line in decibels. Before the first and after the last it is theirs.
- **R144** It goes by the place in the file, over the level of the cue, its fades and what other cues do. It only lowers, so what was matched (R74) never goes over.

### 4.4 Texts

- **R145** A cue can put a text on the screen, on black. It takes the screen, gives it up and fades as a picture does (R115, R118).
- **R146** Its size is a part of the height of the screen. If it does not fit it is made smaller, never cut.

### 4.5 Several loops

- **R147** A cue can have several loops, one after another and never one over another. Each one is heard its times, or until it is left.
- **R148** Leaving acts on the loop that sounds or, between two, on the next one. One order leaves one loop.
- **R149** With **At GO** the last loop repeats. That GO leaves it and all those before it that are left, each at the end of its pass, so what follows always enters.

### 4.6 The interface

- **U36** The menu of the show has **Save the cue list…**.
- **U37** The details of a fade have its level and each output, each with a box that says whether it changes. Those of an audio cue have the balance beside the level of each output that has two sides.
- **U38** The page of the waveform draws the points and the loops. A double click adds a point, a drag moves it, and every point can also be typed.
- **U39** The details of a text cue have the text, its size and its place, and its fade.

## 5. How it works

- `fl-app`: `ui/sheet.rs` makes the page and the table from the show; `projector/` draws the texts.
- `fl-model`: `FadeCue::sends`, `Send::balance`, `Action::Route`, `Part::points`, `Part::loops`, `StillCue::text`.
- `fl-engine`: the director follows each output of a voice and tells the mixer where it goes, turn by turn; `Cut` applies the points, also in each pass; a clip after a loop may have a loop.
- The format of the show is the one that Phase 10 took, 3, which no release has written yet.

## 6. Tests

One for each rule in `fl-model`; the engine sample by sample over the offline backend, with no allocation on the callback; the window for each control; the eight simulated hours with all of it in the show; old shows open as they were.

**Not proved without real equipment:** how a movement between speakers sounds in a room, and texts on a real projector.

## 7. Decided on behalf of the maintainer

- The list is a page for the browser, not a PDF.
- The level drawn only lowers (R144).
- A text is on black, not over a picture.
- With **At GO**, one GO leaves every loop that is left (R149).

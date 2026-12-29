# Phase 9 — Projection

- **Date:** 2026-12-29
- **Status:** Approved by the maintainer on 2026-12-29, who asked to go on with the recommended options without stopping. What was decided on their behalf is in §7
- **Related:** the [design spec](2026-12-24-fauste-live-design.md), whose rules stay in force; [running the list](2026-12-29-phase8-running-the-list-design.md)

## 1. Why

Some shows have a projector: a still picture while the audience comes in, scenes with a video, others in black. Today that needs a second program and a second operator, or two presses at once. One GO must bring the sound and the picture.

**What would make it a failure:** the audience sees the desktop, a notice or a pointer; a picture that fails takes the sound with it; or a press of GO goes to the wrong window.

## 2. Goals and what stays out

- Pictures, videos and black, as cues of the same list, with the same GO, waits, chains, groups and panel.
- One thing on one screen at a time, with a cut or a crossfade between two.
- The sound of a video goes through the outputs, as any other.

Out: several projectors, layers, text, mapping, cameras, streaming, colour correction and playing on another computer. Each is a design of its own.

## 3. Approaches

**How a video is a cue**

- *A kind of its own.* It would need its own loops, parts, pauses, fades, joins and seeks, or do without them.
- *An audio cue with a picture (chosen).* The picture follows the voice. Loops, repeating until GO, pausing, moving through it and its times are those that exist and are proved. A video without sound is silence as long as the video.

**Who decodes the picture**

- *Libraries inside the program.* The best for speed, but each system needs its own build of them, and a damaged file runs in our memory.
- *What each system has.* Three implementations, `unsafe`, and other formats on each one.
- *The `ffmpeg` program, run apart (chosen).* It reads nearly everything, and one that falls or hangs is only a picture that stops. It is not in our packages: on Linux the package asks for it, and on Windows and macOS the operator installs it once. Pictures need none of it, and the check says when it is missing.

**Where it is shown**

- *In the window of the operator.* It would fall with it, and hold the thread that attends to the keys.
- *In the engine.* A failure of the graphics would end the sound.
- *In a third process (chosen).* The engine starts it, tells it what must be on the screen, and starts it again if it falls.

## 4. Rules

### 4.1 What is projected

- **R114** The projection shows one thing: a picture, a video or black. It begins in black.
- **R115** A cue of the kind **Picture** puts a picture file, or black, with a fade (0 is a cut). It stays until something else takes its place, and it ends at once for what follows it.
- **R116** An audio cue whose file is a video may show its picture, from when its sound starts and with a fade. What is seen follows what sounds: its part, its loop, its pauses, and where it is moved in Rehearsal. A video without sound is silence of the same length. One whose picture is longer than its sound goes on in silence to its end.
- **R117** When a video ends by itself, its picture gives way to black, or its last image stays: its cue says which.
- **R118** Stopping a video takes its picture to black in the time of the stop. Stopping a picture cue, the same. **Fade stop all**, **Panic** and a stop cue of everything leave the screen in black. Stopping the others (R92) does not reach a picture, which does not sound.
- **R119** **Black** can be asked for at any moment, in both modes. What sounds goes on.
- **R120** A new thing is not shown until it is ready, and what was there stays meanwhile. If it cannot be shown, what was there stays and a notice says so. A picture that fails never holds a GO or the sound: the opposite of R7, because GO still does what the operator sees that it does.
- **R121** After a failure of the engine a still picture returns, because it makes nothing happen; a video does not (R14). After a normal end, or in another show, the screen is black.

### 4.2 The screen

- **R122** Which screen is of each computer, not of the show: none, a window to rehearse with one screen, or a screen of the system. Nothing is projected until one is chosen.
- **R123** On its screen the projection covers all of it, with nothing else and no pointer. It never asks for the keyboard. If the system gives it, the keys of the show work there too.
- **R124** If its screen is unplugged, the projection hides, a notice says so, and it returns by itself with what must be seen. It never goes to another screen: it would cover the controls.
- **R125** If the projection falls or hangs, it is started again with what must be on the screen, without the sound noticing. If the engine falls, what was on the screen stays for some seconds, until the new projection covers it.
- **R126** A picture is seen whole, with black around, or fills the screen and loses its edges.

### 4.3 The check

- **R127** The check says which pictures cannot be read, that something is to be projected and there is no screen for it, and that `ffmpeg` is needed and is not there.

### 4.4 The interface

- **U31** **Pictures and videos…** and **Black** are in **Add**, and those files can be dropped as the others. A row says what it is.
- **U32** What is projected is always seen below, by its name, with the button **Black**.
- **U33** The details of a cue have how it is seen, its fade and, in a video, what stays at its end.

## 5. How it works

- `fl-model`: `CueKind::Still`, `AudioCue::picture`, and `Live::screen()`, which says what must be on the screen now. It is a state, not an order: whoever gets the last one knows all.
- `fl-video`: finds `ffmpeg`, asks what a video is, and reads its frames at a size and a rate. Pictures are read with the `image` library.
- `fl-engine`: silence for what a video lacks. Its state has what is on the screen and where.
- `fl-app`: `stage.rs`, in the engine process, starts the projection and tells it the last state on its standard input, from a thread of its own. `projector/`, in the new process, draws.
- The projection has its own clock, corrected with each state. The next cue with a picture is opened before its GO, and in a loop the next pass is, so that neither waits.

## 6. Tests

- Each rule in `fl-model`, and what must be on the screen in the random shows.
- Real videos made by the test with `ffmpeg`, where there is one: length, silence, each frame at its time, seeks, damaged files.
- The real process, on a virtual display: what is seen, by its pixels; killed and started again; without its screen.
- The eight simulated hours do not change: the engine does no more than keep a state.

**Not proved without real computers:** a real projector, Windows and macOS, and several hours of video.

## 7. Decided on behalf of the maintainer

1. `ffmpeg` is not in the packages. The cost if wrong: one more step on Windows and macOS.
2. The stops leave the screen in black, also from a picture. The cost if wrong: a press of Escape takes the scenery away with the music. A stop cue of one cue, or the button of its row, does not.
3. A picture that fails does not hold GO (R120).
4. No video on Android, which shows and plays the rest of the show.

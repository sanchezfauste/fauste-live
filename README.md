<p align="center">
  <img src="packaging/icons/fauste-live-128.png" alt="Fauste Live icon" width="128" height="128">
</p>

<h1 align="center">Fauste Live</h1>

<p align="center"><strong>Sound cues for theatre, dance and events, made not to fail during the show.</strong></p>

<p align="center">
  <a href="https://sanchezfauste.com/fauste-live/"><strong>Website</strong></a>
  &middot;
  <a href="https://sanchezfauste.com/fauste-live/guide/"><strong>User guide</strong></a>
  &middot;
  <a href="#build-from-source"><strong>Build from source</strong></a>
</p>

<p align="center">
  <a href="https://github.com/sanchezfauste/fauste-live/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/sanchezfauste/fauste-live/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="Licence: GPL-3.0-or-later" src="https://img.shields.io/badge/licence-GPL--3.0--or--later-blue.svg"></a>
  <img alt="Platforms: Linux, Windows, macOS" src="https://img.shields.io/badge/platforms-Linux%20%7C%20Windows%20%7C%20macOS-lightgrey.svg">
</p>

**Fauste Live** is a desktop application for Linux, Windows and macOS,
written in Rust, that fires sound cues during a live show. The operator
prepares a list of cues and presses **GO** to play the next one. The sound
runs in a process of its own, so it goes on if the window fails.

![Main screen](docs/images/main-screen.png)

The user guide is in English, with AI translations into ten more languages.

> **An early version: rehearse with it before you trust it with a show.** It has
> not been used in a real show yet, and it has run for hours only on one Linux
> computer. See the [Roadmap](#roadmap).

> **Built with AI assistance, provided as is.** Fauste Live, its documentation
> and its translations are developed with substantial help from AI tools. It
> comes without any warranty and you use it at your own risk: see the
> [Disclaimer](#disclaimer).

## Contents

[Features](#features) · [Platform support](#platform-support) · [Install](#install) · [Build from source](#build-from-source) · [Develop](#develop) · [How it is built](#how-it-is-built) · [Versioning and releases](#versioning-and-releases) · [Roadmap](#roadmap) · [Documentation](#documentation) · [Working with AI agents](#working-with-ai-agents) · [The Fauste family](#the-fauste-family) · [Contributing](#contributing) · [Security](#security) · [Disclaimer](#disclaimer) · [Licence](#licence)

## Features

- **A cue list with GO:** scenes, a cue on standby, notes, numbers and colours. Audio,
  fade and stop cues, several at once.
- **GO never surprises:** a second press by accident is ignored, and a cue that
  cannot sound never makes the next one play early.
- **The part that you need:** start, end, fades and loops on the waveform, and the
  channels of a file with more than two. Each loop
  goes on until the operator, or a cue, leaves it at the end of its pass.
- **The level inside a sound:** points on the waveform take it down and up with the scene.
- **The sound at sight:** the waveform of each cue on standby, in what sounds and on
  the buttons of the panel.
- **Ready in a moment:** trim the silences and match the loudness of a cue, a scene or
  the whole show, and undo it in one step.
- **No surprises:** the end of each cue is told, the meters hold their peaks and say if
  the sum went over, and a mixer has a fader,
  a meter and a mute for each output, on the screen or from a MIDI or OSC controller.
- **A panel with pages,** which takes the files that are dropped on it and the width that
  you give it.
- **Cues that fire cues:** a wait before any cue, the next one from its start or
  at its end, and groups that fire several at once or one after another, with a
  crossfade, seen in the list with what they hold. All that is to come is on screen and can be cancelled.
- **Music that waits for the stage:** a cue repeats until GO, and the next one enters
  when the pass ends, with no gap. Pause one cue, or everything, and go on from there.
- **At a time of the day:** the bell of the interval, fired by the clock in the show,
  always announced and never late.
- **A list that changes with the show:** turn off what is not needed tonight, jump to
  another cue, move or change several at once, duplicate, copy settings from one cue to
  others, and find any of them.
- **Pictures and videos on a projector,** from the same list and with the same GO, with
  crossfades and black. They run in a process of their own: if a video fails, the sound
  goes on.
- **A panel of effects:** cues fired at any moment with a button or a key, apart
  from the list and with no effect on it.
- **Rehearsal and Show modes:** in rehearsal, play any cue and jump
  to any moment of it. In the show only GO and the panel start a sound, and nothing
  can be edited by mistake.
- **A check before the show:** what would fail, with the way to mend it, and the
  reading of every file to its end.
- **A show that travels:** it is saved with all its media in one folder that works
  on any computer.
- **Sounds that move:** a fade takes a sound from one output to another, and each output has
  its balance.
- **Words on the screen:** titles and other texts on the projector, with the same GO.
- **The list on paper:** every cue with its notes, as a page to print or a table.
- **A report of each show:** every GO, start, stop and notice with its time, as a
  table. Meanwhile, the computer does not go to sleep by itself.
- **Fired from where you are:** MIDI pedals and pads, other programs with OSC, or a
  phone on the same network, with a code and encrypted. A GO that arrives late is
  never done.
- **It moves the lights too:** a cue sends a MIDI or OSC message to a lighting desk, a
  mixing desk or another program. If it fails, the sound goes on and a notice says so.
- **Any number of outputs:** named outputs, assigned to the channels of each
  computer's sound card, or everything through a single one.
- **A lost sound card does not stop the show:** it goes on in silence and the
  sound returns where it should be.
- **Stop with a fade, and an emergency stop.**
- **Eleven languages,** in the window, the guide and the website.
- **No internet connection, accounts or updates** during the show.

## Platform support

| OS | Audio systems |
|---|---|
| Linux (x86-64, ARM64) | PulseAudio (also on PipeWire desktops), JACK, ALSA |
| Windows 10/11 (x86-64) | WASAPI, JACK |
| macOS 11 or later (Intel, Apple silicon) | Core Audio, JACK |
| Android 10 or later (ARM64, x86-64), phones and tablets | AAudio |

JACK is in the packages and in builds with the `jack` feature.

Formats: WAV, AIFF, FLAC, MP3, AAC, Ogg Vorbis, Opus, WavPack, Monkey's Audio
and DSD, among others.

## Install

The packages of each version are on the
[releases page](https://github.com/sanchezfauste/fauste-live/releases), each file
with a `.sha256` next to it:

| Platform | Packages |
|---|---|
| Debian, Ubuntu | `fauste-live_<version>_amd64.deb` / `_arm64.deb` |
| Fedora, openSUSE | `fauste-live-<version>-1.x86_64.rpm` / `.aarch64.rpm` |
| Any Linux | `fauste-live-<version>-x86_64.AppImage` / `-aarch64.AppImage` |
| Windows | `fauste-live-<version>-x86_64-pc-windows-msvc.msi` |
| macOS | `fauste-live-<version>-macos-universal.dmg` (Apple silicon and Intel) |
| All | Portable archives (`.tar.gz`, `.zip`) per target |

See the [getting started guide](docs/user/getting-started.md) for installing each
one, and for the first start of unsigned builds on macOS and Windows.

## Build from source

The toolchain is pinned in `rust-toolchain.toml` (Rust 1.98.1, edition 2024).
Install [rustup](https://rustup.rs); it picks the right version by itself.

### Linux

| Distribution | Packages |
|---|---|
| Debian, Ubuntu | `sudo apt install build-essential pkg-config libasound2-dev libdbus-1-dev` |
| Fedora | `sudo dnf install gcc pkgconf-pkg-config alsa-lib-devel dbus-devel` |
| Arch | `sudo pacman -S base-devel pkgconf alsa-lib dbus` |

The window system libraries (X11 or Wayland, `libxkbcommon`, OpenGL) are
loaded at run time. Any desktop has them.

### Windows

Install the **Visual Studio Build Tools** with the *Desktop development with
C++* workload (MSVC and the Windows SDK), then rustup. Use the default
`x86_64-pc-windows-msvc` toolchain.

### macOS

```sh
xcode-select --install
```

### Build and run

```sh
git clone https://github.com/sanchezfauste/fauste-live.git
cd fauste-live
cargo run --release -p fl-app               # the window
cargo run --release -p fl-app -- console    # a text interface: `help` lists its commands
```

`FAUSTE_LIVE_HOME` keeps every file of the application in one folder. Without it,
the OS locations are used; see [Data and backups](docs/user/data-and-backups.md).

The packages of this system are made in `dist/` by `scripts/package/linux.sh`,
`macos.sh` and `windows.sh`: see the
[release process](docs/technical/release-process.md). The Android application is made by
`scripts/package/android.sh`: see [Android](docs/technical/mobile.md).

## Develop

### Workspace

| Crate | Role |
|---|---|
| [`fl-model`](crates/fl-model) | The show and its rules as pure functions, editing and undo, the patch, configuration |
| [`fl-engine`](crates/fl-engine) | Preparing cues, the real-time mixer, devices and their loss, the director thread |
| [`fl-video`](crates/fl-video) | Reading pictures and, with the `ffmpeg` program, videos |
| [`fl-store`](crates/fl-store) | Show files, backups, patches, session, configuration |
| [`fl-link`](crates/fl-link) | What the engine and the interface say to each other, also from another device |
| [`fl-control`](crates/fl-control) | MIDI and OSC: orders for the engine, and the messages of the cues |
| [`fl-app`](crates/fl-app) | The `fauste-live` binary: the engine process, the window and the text interface |
| [`fl-mobile`](crates/fl-mobile) | The Android application |

Audio output, file decoding and signal processing are the crates
`fc-backends`, `fc-decode` and `fc-dsp` of
[Fauste Core](https://github.com/sanchezfauste/fauste-core), which the Fauste
applications share.

### Everyday commands

```sh
cargo fmt --all                                        # format
cargo clippy --workspace --all-targets -- -D warnings  # lint (CI fails on any warning)
cargo test --workspace                                 # all tests: no sound card or display needed
cargo run --release -p fl-engine --example go_latency  # measure GO on this computer
cargo deny check                                       # licences, advisories, sources
git config core.hooksPath .githooks                    # enable the hooks (see CONTRIBUTING.md)
```

### Rules the code follows

- **It must not fail during the show.** Where a feature and reliability
  conflict, reliability wins.
- **Nothing plays by itself** after a start, a crash or the opening of a show,
  and one GO never fires two cues.
- **The device callback** never allocates, frees, locks, logs, does I/O or panics.
- **The engine never waits for the interface**, and the interface never blocks.
- **No `unsafe`** outside `fl-mobile`, and no `unwrap`, `expect` or `panic`
  outside tests.
- **TDD:** write the failing test first.
- **English** for all code, identifiers, comments, commits and docs.

## How it is built

The [design spec](docs/superpowers/specs/2026-12-24-fauste-live-design.md) is
binding: the rules of the show, the processes, the engine, the latency
objective and the phases. Each phase is split into plans in
[`docs/superpowers/plans`](docs/superpowers/plans), executed with test-driven
development and reviewed, and reaches `master` through a pull request once CI
is green on every system.

In short:

- the engine, the interface and the projection are **processes of their own**: the
  sound goes on if the others fail;
- the **rules of the show** are pure functions, with at least one test for each;
- cues are read and decoded before their GO, so the disk is not in its way;
- a device that is lost does not stop the time of the show.

Details are in the [technical documentation](docs/technical/README.md).

## Versioning and releases

- [Semantic Versioning](https://semver.org/spec/v2.0.0.html) and
  [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/)
  (`feat(engine): …`, `fix(app): …`, `docs: …`).
- [release-please](https://github.com/googleapis/release-please) keeps a release
  PR open that bumps the version and writes the changelog. Merging it tags
  `vX.Y.Z`, publishes the GitHub release and attaches the packages.
- See what comes
  [before a release](docs/technical/release-process.md#before-a-release).

## Roadmap

| Phase | Content | Status |
|---|---|---|
| 0. Fauste Core | The shared audio libraries, in their own repository | done |
| 1. A simple show, end to end | Engine and interface in two processes, cue list with GO, audio, fade and stop cues, outputs, autosave, undo, measured latency | built; being measured on real computers |
| 2. Building a show | Trimming on the waveform, loops, waits, groups, auto-continue and auto-follow, free-fire panel | done |
| 3. Safety of the show | Editing locked in Show mode, check before the show, portable project, show report | done |
| 4. Release 1.0 | Long and load tests, packages, guide, website | in progress |
| 5. Android | The show plays on the phone or tablet | built; to be tried on real phones |
| 6. Version 1.1 | Ducking, pre-listen, MIDI and OSC, control from another device | built; to be tried with real controllers and phones |
| 7. The sound at sight | Waveforms everywhere, trimming silences and matching levels on request, better meters, level of each output, pages of the panel, eleven languages | done |
| 8. Running the list | Repeating until GO, pause, stopping the others, cues that are off, groups that are seen, times of the day, jumps, duplicate, copy settings, find, several cues at once | done; to be tried in rehearsals |
| 9. Projection | Pictures, videos and black on a projector, from the same list | done on Linux; to be tried with real projectors, and on Windows and macOS |
| 10. Messages | Cues that send MIDI and OSC to lights and other devices | done; to be tried with real desks |
| 11. The shape of a sound | The list on paper, sounds that move between outputs, the level drawn on the waveform, texts on the screen, several loops | done |

## Documentation

- [Website](https://sanchezfauste.com/fauste-live/) and the [user guide online](https://sanchezfauste.com/fauste-live/guide/)
- [User guide](docs/user/README.md) (the source of the online guide, which is also
  available in ten more languages, translated with AI)
- [Technical documentation](docs/technical/README.md)
- [Design spec](docs/superpowers/specs/2026-12-24-fauste-live-design.md) and [implementation plans](docs/superpowers/plans)

## Working with AI agents

The project is developed with Claude Code and the **superpowers** skills.
[`CLAUDE.md`](CLAUDE.md) is the canonical guide for agents (rules, commands,
workflow). [`AGENTS.md`](AGENTS.md) points other agents to it.

## The Fauste family

- [**Fauste Player**](https://github.com/sanchezfauste/fauste-player): radio playout for the desktop.
- [**Fauste Keys**](https://github.com/sanchezfauste/fauste-keys): an arranger keyboard for the desktop.
- **Fauste Live**: sound cues for theatre, dance and events.
- [**Fauste Audio Inspector**](https://github.com/sanchezfauste/fauste-audio-inspector): what an audio file really holds, explained (no release yet).
- [**Fauste Core**](https://github.com/sanchezfauste/fauste-core): the audio libraries they share.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## Security

See [SECURITY.md](SECURITY.md).

## Disclaimer

Fauste Live, its documentation and all its interface texts and translations
are developed with substantial help from AI tools and may contain errors.

The program is provided "AS IS", without warranty of any kind, express or
implied, including the warranties of merchantability, fitness for a
particular purpose and non-infringement. You use it entirely at your own
risk. To the maximum extent permitted by applicable law, the author and the
contributors are not liable for any damages of any kind, whether direct,
indirect, incidental or consequential, including interrupted or wrong shows,
loss of data, loss of revenue or audience, and damage to equipment or hearing
caused by audio levels.

The operator is solely responsible for checking that the program is fit for
their use, for supervising the show, and for holding the rights and licences
for the content they play.

This notice summarises, and does not replace, sections 15 and 16 of the
[GNU General Public License](LICENSE) (disclaimer of warranty and limitation
of liability).

## Licence

Fauste Live is free software, released under the
[GNU General Public License](LICENSE) version 3 or (at your option) any later
version (`GPL-3.0-or-later`). Copyright (C) 2026 Marc Sánchez Fauste.

[`NOTICE`](NOTICE) adds one term, under section 7(b) of the licence: anyone
who conveys the program, modified or not, must keep this attribution, with
its link, in the program's About window (or the equivalent screen that shows
credits to users):

> [Fauste Live](https://github.com/sanchezfauste/fauste-live) by Marc Sánchez Fauste

A modified version may present it as "Based on Fauste Live by Marc Sánchez
Fauste".

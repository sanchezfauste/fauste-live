# Phase 5, Plan 2: The Android Application

**Goal:** a show is prepared, taken and fired on a phone or a tablet, and it goes on
without its window, with the screen off and during a call.

**Spec:** [design](../specs/2026-12-24-fauste-live-design.md) §3.4.

**Approaches considered:** the shell of Fauste Player, with the engine in the activity's
process and a patched window library; a service with its own process, with the window
library as it is. The second one.

## Tasks

- [x] `fl-mobile`: the calls of the service and those of the activity (N1, N9).
- [x] The service: foreground, awake, sound focus, notification (N2 to N4).
- [x] Choosing files and folders with the system, and copying them (N5, N6).
- [x] Back, the keyboard, the bars of the system (N8).
- [x] The default output, which Android does not list (N7).
- [x] What is unplugged does not send the show to the speaker (N7).
- [x] `scripts/package/android.sh`, the checks of CI and the build of a release.
- [x] Tried on an emulator; guide, documentation and pull request.

## Proved on an emulator (Android 14)

| | |
|---|---|
| The window is killed while a cue sounds | the sound goes on; opening it again shows it |
| The engine is killed | another one in about a second, the standby in its place, nothing sounds |
| The screen is switched off | the cue goes on |
| A call | the cue goes on, with a notice |
| Back in Show | the application goes to the background and stays in the foreground service |
| Back with nothing on | both processes end |
| A show is brought from a folder, and taken to another | with its audio |

## Rulings during the work

- Ruling: the package is `com.sanchezfauste.faustelive`, from Android 10 — as Fauste
  Player — if wrong, it cannot change after the first publication.
- Ruling: a release has the Android files only when the key of the maintainer exists —
  a file signed with the test key could never be updated — if wrong, they are attached
  by hand.
- Ruling: the application does not ask to be left out of the saving of battery — the
  service in the foreground is what the system offers for this — if wrong, a button in
  Settings.
- Ruling: the report of the show is written, but its button is not on the phone — there
  is no folder to open — if wrong, it is taken with the show.

- Ruling: with nothing plugged from the start, the speaker of the device is the output —
  it is what is there, and rehearsing without it would be impossible — if wrong, it is
  asked for the first time.

## Pending

- A real phone: latency, a real call, Bluetooth, USB sound cards, and N7 with real
  headphones. An emulator has nothing to unplug: only its part in Rust has a test.
- The key of the release, which only the maintainer can make and keep.

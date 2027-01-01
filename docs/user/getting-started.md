# Getting started

## Installing

The files are on the
[releases page](https://github.com/sanchezfauste/fauste-live/releases).

| System | File | How |
|---|---|---|
| Debian, Ubuntu | `.deb` | `sudo apt install ./fauste-live_<version>_amd64.deb` |
| Fedora, openSUSE | `.rpm` | `sudo dnf install ./fauste-live-<version>.x86_64.rpm` |
| Other Linux | AppImage | Allow it to run as a program and open it. It needs FUSE |
| Windows 10 and 11 | `.msi` | Open it |
| macOS 11 or later | `.dmg` | Drag the application to *Applications* |
| Android 10 or later | `.apk`, when the release has it | Open it on the phone and allow the installation. See [On a phone or a tablet](phone.md) |

For a show, on Linux prefer the `.deb` or the `.rpm` to the AppImage: there are
fewer parts that can fail.

The installers are not signed yet, so the system warns the first time:

- **Windows:** choose *More info* and then *Run anyway*.
- **macOS:** open *System Settings*, *Privacy & Security*, and choose *Open
  Anyway*.

The program never updates by itself. Do not install a new version on the day
of a show.

## A first show

1. Open Fauste Live. There is an empty show, in **Rehearsal** mode.
2. Press **Add**, **Audio files…** and choose some. You can also drop them on the
   list. Each one is a cue.
3. The first cue is on **standby**, in green. Press **GO**, or the space bar: it
   sounds, and the next one goes on standby.
4. **Fade and stop all**, or Escape, fades everything and stops it. Escape twice
   stops at once. Each cue that sounds has its own stop, with the sign of what it will
   do: first it fades, and while it fades, a square that cuts it. A band over the button
   shows how much of the fade is left.
5. In the menu with the name of the show, **Save as…** gives it a place. From then
   on it is saved by itself after every change.

Next: [Cues and GO](cues.md).

# Files and settings

## The show

The show is one `.fauste-live` file. It does not hold the audio: it knows where each
file is. Files in the folder of the show, or inside it, are found again when the
whole folder moves. [Save with its media…](show.md#to-another-computer) gathers them
all.

It is saved by itself a second after each change. The ten versions before are next to
it, as `.bak1` (the newest) to `.bak10`. If the file is damaged, the newest good one
opens and a notice says so.

A new show is kept in the folder of the application until **Save as…** gives it a
place.

## The folders of the application

| System | Show data, reports and logs | Settings |
|---|---|---|
| Linux | `~/.local/share/faustelive` | `~/.config/faustelive` |
| Windows | `%LOCALAPPDATA%\Fauste\Fauste Live` | `%APPDATA%\Fauste\Fauste Live` |
| macOS | `~/Library/Application Support/org.Fauste.Fauste-Live` | the same |

With the environment variable `FAUSTE_LIVE_HOME`, everything is in the folder that it
names.

## Audio files

WAV, AIFF, FLAC, MP3, AAC, Ogg Vorbis, Opus, WavPack, Monkey's Audio, DSD and others. A
file with more than two channels is reduced to stereo, or you
[choose its channels](sound.md#files-with-more-than-two-channels).

For a show, WAV or FLAC at the rate of your sound card (usually 48 000 Hz) is the
least work for the computer.

## Keys

| Key | |
|---|---|
| Space | GO |
| Escape | Fade and stop all; twice, stop now |
| ↑ ↓ | Move the standby |
| Ctrl+Z, Ctrl+Shift+Z | Undo, redo |
| Ctrl+O, Ctrl+N | Open a show, new show |
| Delete | Delete what is selected |

On macOS, ⌘ takes the place of Ctrl. While you type in a field, the keys write in
it: Escape leaves the field first. The first four can be changed in **Settings**.

## Settings

- **Language:** that of the system, English or Spanish.
- **Ignore a second GO within:** the protection against a double press.
- **Fade of the stops:** how long **Fade and stop all** takes.
- **Cues that are kept ready**, and the **memory** for them: more is safer with slow
  drives, and uses more memory.
- **Sample rate** and **Buffer:** a smaller buffer answers sooner and asks more of the
  computer. They take effect the next time that you open the program.

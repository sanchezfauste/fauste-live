# Data and backups

## The show

The show is one `.fshow` file (`.fauste-live` until version 0.2.0: those still open and are
saved where they are). On Windows, and on Linux with the `.deb` or `.rpm` package, a double
click on it opens the application with that show. It opens in Rehearsal and while nothing
sounds, so it never stops a show. It does not hold the audio: it knows where each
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

The folder `analysis`, with the waveforms, can be deleted at any moment: they are made
again. It never takes more than 512 MB when the application starts.

## Pictures and videos

See [what can be projected](projection.md#adding-them). **Save with its media…** copies them too.

## Audio files

WAV, AIFF, FLAC, MP3, AAC, Ogg Vorbis, Opus, WavPack, Monkey's Audio, DSD and others. A
file with more than two channels is reduced to stereo, or you
[choose its channels](sound.md#files-with-more-than-two-channels).

For a show, WAV or FLAC at the rate of your sound card (usually 48 000 Hz) is the
least work for the computer.

If you change a file with another program, the application takes the new one some seconds
after it stops changing. In Show, the cues that are ready keep what they had until you go
back to Rehearsal, so that nothing holds a GO.

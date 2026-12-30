# Files (`fl-store`)

Every file is untrusted. A damaged one gives a warning or an error, never a
crash; a test changes a show file byte by byte to check it.

| File | Where | Content |
|---|---|---|
| The show, `.fshow` (`.fauste-live` until 0.2.0, S8) | where the operator wants, or `data/drafts` | `schema_version`, an `id` and the show |
| `<show>.bak1`… | next to it | The `store.backups` versions before, 1 the newest |
| `patches/<id>.json` | data | The patch of that show on this computer (R18), with the level of each output (R76) |
| `session.json` | data | The open show, its standby cue (P6), the mode (R32) the times that were accepted and the picture that is projected. A normal end leaves the last two out (R103, R121) |
| `analysis/` | data | What the audio files are like ([the analysis](interface.md#the-analysis-of-the-files)). It can be deleted: it is made again |
| `audio-folder.json` | data | Where audio files were chosen the last time |
| `rescued/<id>.fshow` | data | A show whose own file could not be written (S4) |
| `config.json` | configuration | Only the values that differ from the defaults need to be there |
| `remote-code`, `remote-place.json` | data | The code to control this computer, and the one that this device controls ([remote](remote.md)) |
| `engine.lock`, `engine.json` | data | The engine that runs, and how to reach it |

`FAUSTE_LIVE_HOME` moves everything to one folder, with `config`, `data` and
`logs` inside.

- **Paths** under the folder of the show are relative, with `/`. A name that
  is not valid Unicode is written as its raw units.
- **Writing** goes to a temporary file that takes the place of the old one.
  The same content is not written again.
- **A damaged value** of a cue that only informs (number, name, notes, colour)
  takes its default, with a warning. One that says what sounds is never
  guessed: the file counts as damaged.
- **A damaged scene** is left out, with a warning, and its cues stay.
- **A damaged file** opens its newest good backup and is copied as
  `<show>.damaged1`. A file of a newer version is refused, without looking at
  its backups.

The `Saver` thread writes `store.save_debounce_ms` after the first change. A
file that fails is tried again every 5 seconds.

## The show with its media

`save_portable` makes a new folder with the show file and a `media` folder, and
copies each file once (S7). The names are good on every system: characters that
some refuse are changed, and two that differ only in capitals get a number. The
show file is written last, so a folder that has one is whole. If the copy is
stopped or fails, its folder is removed, which can hold nothing else because it
was made by it. A file that cannot be read is returned in `missing`.

## The report of the show

`Reporter` writes one CSV table for each show in `data/reports`, on its own
thread and with every row on the disk before the next one (I1). It keeps the last
`report.kept` (I2) and only removes files whose name has the shape of a report.
The director makes the records with their moment, and `fl-app/src/report.rs`
puts them in words.

## The shows that the application keeps

With `Paths::with_shelf` (Android) each show is in `data/shows/<id>/`, with its audio in
`media/`. `shelf` lists them, `adopt_show` moves a whole folder in, `keep_media` a file, and
`delete_show` deletes only what is inside that place (N5, N6).

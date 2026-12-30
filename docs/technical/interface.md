# The interface (`fl-app`, `src/ui`)

The window is one more interface of the link: it draws what the engine sends
and sends what the operator does. It decides nothing about the show.

| Module | Content |
|---|---|
| `window` | Joins the screen to the connection, the dialogs and the window library |
| `system` | What the window asks of the system: choosing files, Back, the screen on. `Desktop` here, and Android in `fl-mobile` |
| `compact` | The layout for small screens (U17 to U19) |
| `shows` | The shows that the application keeps, where files are not seen (N5) |
| `screen` | `Screen`: what is known, the page that is open, what the operator asks for. It has no processes or sockets, so the tests drive it |
| `view` | What follows from what is known: rows with folded scenes, notices by gravity |
| `controls`, `notices`, `list`, `sounding` | The parts that are always there |
| `editor` | The details of a cue or a scene |
| `several` | The cues that are selected together, and what is done with all of them (R150, U40) |
| `find` | What is looked for in the list and the panel (R113) |
| `settings_of` | Copying the settings of a cue to others (R112) |
| `part`, `floating` | The window of a cue with its waveform, and what all the windows share (U42, U48) |
| `fader` | The fader of a desk, and its law (U44, U47) |
| `shape` | The waveforms of the panel, of what sounds and of the standby cue, and the list of files whose analysis is wanted |
| `propose` | Trimming the silences and matching the levels: what is asked, what came, and one edit for all (R73 to R75), and what enters (R156) |
| `portable` | The copy of the show with its media: its progress and how it ended. The window makes it on a thread of its own |
| `check` | What would not work, with the way to it, and the reading of whole files, which the window does on a thread of its own |
| `meters` | The levels of the outputs, with their peaks (U22) |
| `mixer` | The strip of each output: `fader` and `meters`, upright (U57) |
| `cards` | What sounds as cards in a column, where there is room (U55). `sounding` has the strip of the other sizes, and what both share |
| `clocks` | The three times of a cue in the list, and which one runs (U53) |
| `pages` | The pages of the panel (R80, R81, U54) |
| `panel` | The buttons of the panel, beside the list. Where both do not fit, the one that is being edited is seen |
| `outputs`, `settings`, `about` | What is in the windows, or takes the place of the list |
| `keys`, `i18n`, `theme`, `widgets`, `media` | Keys, texts, look, shared controls, kinds of file |

## What protects the show

- GO and the stops act when they are **pressed**, not when they are released.
- The keys of the show are read before any control sees them. A held key counts
  once. In a text field they type, and Escape leaves the field first; with a
  menu open, Escape closes it first.
- Nothing covers GO or the stops: what is opened is a window over the list (U48), or on a small
  screen takes its place, and menus
  open over the text of the standby cue (U3).
- Notices have their own strip. Nothing moves when one arrives (U6).
- The details open once a double click is no longer possible, so the second
  click never lands on them. A double click puts the cue on standby.
- Without an engine, what the operator does is dropped, never kept for later: an
  old GO never sounds.
- The rows have no button (U12). In the details of a cue, the second click of two on
  play does not stop what it started; the stop of the strip below always acts.
- In Show the interface offers neither play nor the seek bar, and the engine
  refuses them anyway (R35).
- A change is shown at once, and undone on the screen if the engine refuses it.

## The analysis of the files

`fl-app/src/shapes.rs` has one thread of low priority in the window (R71). The engine does
not know of it. The screen says which files it wants, in the order of the show and with the
one of the open page before all, and each list takes the place of the one before: a file
that is no longer in it stops being read. While the show sounds in Show, the reading waits
(R72), and what is on disk already still comes.

[`fc-analysis`](https://github.com/sanchezfauste/fauste-core/blob/master/docs/technical/analysis.md)
reads the file and keeps what it found in `data/analysis`, in stretches of 5 ms. The loudness of a whole file comes
from the same reading; that of a part is measured when it is asked, on a thread of its own. The window
keeps three bytes for each one, 2 MB for an hour. What is drawn is worked out once for each
place and width, not in every frame. A screen that controls another computer asks for
nothing, and shows plain bars.

## Files, dialogs and the engine

Dialogs, the connection and the start of an engine run on other threads (U4).
The engine process looks at how long each file is, and every 5 s at its size and the
time of its last change (`files.rs`). One that changed is read again when two looks agree,
so never while it is written, and the engine and the window are told (R78).

The window opens after waiting up to two seconds for the engine, so a second
copy of the application leaves without being seen. A window that panics does
not say goodbye, and the engine starts another one (P3).

No system says where the pointer is while files are dragged over the window. What is
dropped waits for the next movement of the pointer, up to half a second, to know whether it
goes to the list or to the panel (U23).

## The cue list on paper

`ui/sheet.rs` makes a page or a table of the whole list in memory (R137), with the same texts
as the rows, and `window.rs` writes it where the operator says and opens it. The page loads
nothing, and what the show says goes through `safe` (R138).

## Drawing

The window draws when something changes: once a second for the clock, and with
every state of the engine while something sounds. It does not wait for the
display, so a key is attended to at once. Without a graphics card it is drawn
by the processor, which cost almost two cores at 1440 × 860 while sounding
(measured on a virtual display). The sound is in another process.

## Texts

`locales/en-US/main.ftl` is the source. The other ten files, `locales/<tag>/main.ftl`,
are its translations, made with AI, and a change of a text updates them all.
`tests/texts.rs` checks that every language has the same messages and its plurals, and
`u25_…` in `tests/screen.rs` that every page fits a phone in each of them. A new language
is one file and one entry of `LOCALES` in `ui/i18n.rs`.

## Tests

`tests/screen.rs` uses the whole screen by the names of its controls, with the
rules of `fl-model` behind it, without a display. `scripts/package/icons.sh`
makes the sizes of the icon from `packaging/icons/fauste-live.svg`.

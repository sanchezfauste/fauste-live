# Projection (`fl-video`, `fl-app`)

Its design is in the
[spec of Phase 9](../superpowers/specs/2026-12-29-phase9-projection-design.md). Three
parts, so that no failure of a picture reaches the sound:

| Part | Where it runs | What it does |
|---|---|---|
| `fl-video` | | Finds `ffmpeg` and `ffprobe`, says what a video is, reads its images; reads pictures with the `image` library |
| `stage.rs` | The engine | Starts the projection, tells it what must be seen, starts it again |
| `projector/` | `fauste-live projection` | Draws |

## What they say

The projection gets an `Order` on its standard input, with the frames of the
[link](processes.md#talking), each time that something changes: the screen, the thing that is
seen with its serial number, where its sound is, its loop, and what may come next. An order
is the whole of it and replaces the one before. A thread writes them and keeps only the last,
so the engine never waits.

It answers on its standard output: that it is alive, each second, and whether its screen is
there; a file that cannot be seen; the keys of the show, if the system gave it the keyboard.

`Order::shown` has the position less the delay of the output, because the sound is heard
later than it is mixed.

## Drawing

- `follow.rs` counts by itself and comes near what the engine says little by little. Farther
  than 0.15 s, it was moved, and it goes there at once.
- `load.rs` opens files on other threads. The next two cues with a picture are open before
  their GO, and in a loop the next pass is too.
- `layers.rs` puts each new thing over what was there, once its first image is ready (R120),
  and forgets what it covers.
- A text (R145) is a `Thing` with no file. `layers.rs` draws it each time with the fonts of the
  application, at the size of the window. The size that fits is looked for with small letters,
  so that the memory of the letters does not fill (R146).
- `window.rs` keeps the window on its screen. A new process does not open its window until it
  has its first image, so that it covers the one of a projection that was left alone.

`ffmpeg` gives each image at the size of the screen, at most `projection.max_height` lines,
as raw pixels through a pipe. Six are ready ahead; then it waits. It can only open local
files.

## When something falls

| | What happens |
|---|---|
| `ffmpeg` fails | The picture stays or is not shown, and a notice says so |
| The projection dies, or says nothing for 5 s | Another one starts, as often as the interface may (`interface.max_restarts`). After that, only choosing a place again starts it |
| The engine dies | The projection keeps its picture for 10 s. The new engine starts another one, with the picture of `session.json` |
| The screen is unplugged | The window hides and looks for it each second. It never goes to another one |

A new window may be black for some images before it shows its own.

## Trying it

`FAUSTE_LIVE_FFMPEG` is the folder of another `ffmpeg`. A screen that is not there:

```sh
Xvfb :9 -screen 0 1920x1080x24 &
DISPLAY=:9 cargo run -p fl-app
```

# Pictures and videos

With a projector, one GO brings the sound and the picture. Pictures, videos and black are
cues of the same list, with the same standby, waits, chains, groups and
[panel](panel.md).

## Before you start

1. Connect the projector. In the settings of the system, use it as **another screen**, not
   as a copy of yours.
2. In **Settings**, **Projection**, choose that screen. With only one screen, choose
   **A window, to rehearse**.
3. For videos, the computer needs [FFmpeg](https://ffmpeg.org/download.html), a free program
   that reads them. The settings say if it is missing. Pictures do not need it.

| System | How to install FFmpeg |
|---|---|
| Debian, Ubuntu | It comes with the `.deb`. If not, `sudo apt install ffmpeg` |
| Fedora | `sudo dnf install ffmpeg-free` |
| Windows | `winget install ffmpeg` in a terminal |
| macOS | `brew install ffmpeg`, with [Homebrew](https://brew.sh) |

The screen is of each computer, and does not travel with the show. Nothing is projected
until you choose one. It covers all of that screen, with no pointer and no notices.

![The settings of the projection](../images/guide/projection.png)

## Adding them

**Add**, **Pictures and videos…**, or drop the files on the list.

| Cue | What it does |
|---|---|
| **Picture** | Stays on the screen until something else takes its place. PNG, JPEG, WebP, TIFF, BMP, or the first image of a GIF |
| **Video** | Its picture on the screen, and its sound through the [outputs](outputs.md). MP4, MKV, MOV, WebM and many others |
| **Text on the screen** | Words on black: a title, a date, what a song says |
| **Black screen** | Leaves the screen in black |

A video is a sound with a picture: its [part, fades and loops](sound.md), its level, pausing,
**At GO** and **Lower the others while it sounds** work the same, and the picture follows. Without
**Project its picture**, only its sound is left.

Each one has in its details:

- **On the screen:** all of it, with black around, or covering the screen and losing its
  edges.
- **Fade of the picture:** how long it takes to come in over what was there. With 0 it cuts.
- **At its end stays**, in a video: black, or its last image.

![The details of a picture](../images/guide/picture.png)

### Texts

**Add**, **Text on the screen**. Write **What it says**, on as many lines as you want, and
choose the height of its letters and where it goes: at the top, in the middle or at the
bottom.

- A text takes the place of what was on the screen, on black: it does not go over a picture or
  a video.
- If it does not fit, it is made smaller, never cut.
- For titles that follow one another, use a cue for each one and GO. With a **fade** they cross.
- It is written with the letters of the application: Latin, Greek and Cyrillic. Try others
  before the show.

One thing is seen at a time. A new one does not come in until it is ready, and what was
there stays meanwhile.

An example: a picture while the audience comes in, a video for the storm, and black.

1. Picture `Forest.png`.
2. Video `Storm.mp4`, with a fade of 2 seconds, that leaves black at its end.
3. Audio `Rain.wav`, with nothing on the screen.
4. Picture `Forest.png`, with a fade of 4 seconds.

## During the show

What is projected is always written with what sounds, with the button **Black**.
Black does not stop the sound.

**Fade and stop all** and **STOP NOW** leave the screen in black too. To end only the music,
stop its cue from what sounds.

If something fails, the sound goes on:

| What you see | What happens |
|---|---|
| **… is not seen on the screen** | What was there stays. GO goes on as always |
| **The screen of the projection is not there** | It was unplugged. The picture returns by itself with it, and never goes to your screen |
| The picture goes for an instant and returns | The projection failed and started again |

After a failure of the whole program a picture returns to the screen. A video does not:
press GO.

## So that it goes well

- Rehearse with the real projector and its cable.
- Use videos no larger than the projector: 1080 lines are enough for nearly all. **Most
  height of a video** in the settings lowers the larger ones, but they still have to be read.
- In the settings of the system, turn off the notifications and the screen saver.
- The keys of the show work in the projection too, if the keyboard ends up there.

On a phone or a tablet nothing is projected: a video only sounds.

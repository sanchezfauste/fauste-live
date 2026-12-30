# The engine (`fl-engine`)

It plays the show of `fl-model` on real devices.

| Module | Content |
|---|---|
| `reader` | Files to clips, and the rest of the long ones ahead of the sound |
| `clip` | A cue ready to sound: its start in memory (`head`) and a ring with the rest (`tail`) |
| `mixer` | The sound of one device, on its callback |
| `bus` | One device: its stream, its mixer and the virtual clock |
| `director` | Takes the actions of the model to the mixers and prepares the next cues |
| `tone` | The tone that tries an output (R77) |
| `listen` | What the operator hears in the headphones, apart from the show (R58) |
| `engine` | The thread of the director, and the `View` that the interface draws |

## From GO to the sound

`Engine::command` puts the command in a queue and wakes the director. `Live`
answers with actions; `Start` sends a voice, whose clip is already in memory,
to the mixer of each of its devices through a lock-free queue. It sounds in
the next block.

The director looks after everything else every 10 ms while something sounds,
loads or is lost, and every 250 ms otherwise.

## Videos

A video is an audio cue: `sound.rs` gives the readers its sound, or silence if it has none,
and more silence if its picture is longer (R116). `State::screen` adds to what the model
says where the voice is, and which cues with a picture may come next.

## Files that change

`file_changed` drops what was prepared of a file that another program changed, and it is
prepared again. In Show it only notes the file, until Rehearsal comes back; a cue that was
broken has nothing to lose, and is prepared at once (R79). What sounds has its own reading,
or its own memory, and does not see the change.

## Pre-listen

`listen` adds to the director a voice that `Live` does not know. Its route is in
`Config::listen`, and is compared with the channels of every output before it starts and
after each change of the show, the patch or the configuration (R59). It uses the mixer of
the card when the show has it open, and opens a device only while it is needed. Its file
is asked for when a reader is free (R60).

## The level and the tone of an output

The level of an output is in the patch (R76). `Director::pan` multiplies it into the gains
of each voice, so a change is a ramp of the pan, with no other clip. `tone` plays a
clip made in memory, as a voice that `Live` does not know, through the same gains (R77).
It does not follow its output to another device.

The window and the controllers may move different outputs at once, so each one sends only its
change (`Message::Strip`), and never a whole patch that would undo the other. A muted output has
no gain and keeps its level (R162).

## Preparing cues

- The standby cue, the `preload.cues` audio cues that follow and the selected
  one are kept ready (E1), the most urgent first.
- So are the cues that what was fired will fire. Those of the standby (all, if
  it is a group) and those that already wait are never left out for memory, or
  a GO or a chain would wait for ever.
- The first `panel.ready` cues of the panel come last, with the memory that is
  left (R48).
- A file of up to `preload.whole_secs` is whole in memory, and its clips share
  it: the cue can be repeated at once while it is near or sounds.
- A longer one is a head and a ring. Firing it uses them, so the cue is
  loading again until its start is read. GO on it meanwhile waits (R8).
- `preload.memory_mb` counts what is ready and the worst case of what is being
  read. The standby cue is prepared whatever it says (E4).
- There are three preparers, and cues other than the standby use two at most:
  files that hang do not hold the standby cue.
- A broken file is tried again every 5 seconds, and told once.
- Decoders run under `catch_unwind`: a file can only damage its own cue.

## The mixer

`Mixer::render` never allocates, frees, locks, logs, does I/O or panics; the
tests render under `assert_no_alloc`. What it no longer needs goes back to the
director through a second queue.

The part that a cue plays (spec §4.9) is made by the reader, not by the mixer,
and so are the channels of the file that it chooses (R50):
`Cut` starts and ends at a frame and applies the fades by the place in the file,
so they are the same after a seek or on another device. The level that is drawn (R143) is
applied there too, also in each pass (R144). With a loop the clip has
no end: `Passes` writes one pass after another, each with an exact number of
frames, and `Clip::looped` holds a second clip, already in memory, with what
follows, which may have a loop of its own (R147). The mixer changes to it at the end of a pass, when `Mix::Leave` asked
for it or no passes are left, and gives the old one back to be freed. `Place`
turns the time that has sounded into the place in the file, loop after loop: `Shared::left`
says when each one was left, and the director plans the same end for every device. Each
loop keeps its file open, so a cue plays up to `MOST_LOOPS`.

What is heard once more (R160, `repeat.rs`) goes on in the same voice. The director reads the
start of the cue again as soon as it is asked for and sends it as `Mix::Again`; `Mix::Repeat`
turns it on or off. The mixer changes the clip in the sample after the last one, and with it
`Shared`, so that the account of the new pass starts at 0: the director knows that it began when
that `Shared` says that it started. If the end came first, the voice goes to its start as with
any move, a moment late.

A seek (R34) prepares the clip of the new moment on every device while the
voice goes on. When all are ready, `Mix::Release` ends the old part with a
de-click and frees its identity, and the new part rises in the same block with
the level and the fade of that moment. Only the last seek asked for counts, and
if the file cannot be read the voice stays where it is.

A voice has five gains, multiplied: its level, its pause, what another cue lowers it
(`Mix::Duck`, R55), a stop that only goes down, and its pan (left and right into each channel of the device). Every change
is a ramp of at least `engine.declick_ms`. A voice whose file is late plays
silence, counts it (`State::starved`) and goes on; its fades and stops take
the time they should.

## Waits and chains

The director calls `Live::tick` in each turn, and its thread sleeps no longer
than `next_due`, so a wait ends at its moment within the block of the device. A
**follow** counts from when the director sees that the voice ended, some 10 ms
later.

## Joins, pauses and crossfades

- **Join** (R86, `join`): the voice is already in the mixers with `after`, and begins on the
  sample that follows the last one of the other. If it plays on another device, or a device
  changes, it starts as any other, some hundredths of a second later.
- **Pause** (R88): the mixer fades the voice out and then reads no more of its file. The
  fades that the director follows move by the time that it was paused.
- **Crossfade** (R98): `follow_crosses` compares what is left of each voice of a group in
  order with the length of the next one. `Place::length` knows it once the file is read.

## Moving between outputs

Each output of a voice is a `Way` of the director (R139), with a fade of its level and one for
each side, so several fade cues cross. While one moves, `follow_ways` tells the mixer in each
turn where the gains will be 20 ms later, and `Mix::Pan` goes there in a straight line. The
callback does nothing new, a turn that comes late leaves no jump, and the level of the output,
the patch, a seek and a pause need no case of their own (R142). An output on another device
gets its clip as any voice that moves there, some tenths of a second later (R140).

## The clock of the computer

`Setup::clock` says the time of the day, and is asked in each turn while the show has times
and is in Show. The thread sleeps no longer than until the next one. The file of the next cue
with a time is never left out for memory.

## Files that do not answer

Each long file is read on a thread of its own, so a disk that hangs silences
only its cue. Three threads prepare cues, one of them always for the standby;
when all of them wait, another one starts, up to 32.

## Devices

- Outputs with no patch use the default device, chosen once when the show
  opens: a change of the system's default does not move the sound (R25).
- A device opens with all its channels, at `output.sample_rate` or the nearest
  rate it has.
- Opening and closing happen on threads of their own, because some systems
  take long.
- A device is lost when its system says so, when it cannot be opened, or when
  it asks for no sound during `output.stall_ms`. The director then renders its
  mixer with a virtual clock (R22) and looks for it every `output.retry_ms`.
  The returned device takes over at its first block (R24).
- Each opening has a generation. A callback left over from a previous one
  plays silence and does not move the show on.
- With no device at all the show still runs, in silence.

**Moving a sound to another device** (`send_elsewhere`, R25) reads the file
again 0.3 s ahead of the sound and starts it there with a delay, or skips what
is already past. The level and the fade in progress go with it. The old part
goes on with a pan of zeros and ends by itself. The same happens when a device
returns with another rate.

## Tests

`Readers::by_hand` and `threads: false` leave the time and the work in the
hands of the test, over the offline backend of Fauste Core: every sample can
be checked. `tests/it/engine.rs` runs the real threads on a device with no
sound card.

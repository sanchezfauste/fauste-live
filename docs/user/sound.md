# The part of a sound

In the details of an audio cue, **Configure…** opens its window, with its waveform.
Drag the marks or type the times. The wheel, or two fingers on a screen that is touched, bring the waveform near, and **See it
whole** takes it back.

![The window of an audio cue: a loop over the waveform, and the line of its level](../images/guide/cue-window.png)

## Start, end and fades

- **Start** and **End** choose what is heard of the file. The file never changes.
- **Fade in** counts from the start, and **Fade out** ends at the end.

If the cue sounds already, the changes are heard the next time that it is fired.

## The level inside a sound

With points over the waveform, the level follows the scene without more cues: the music goes
down while they speak and comes up after.

- **Double-click** the waveform, or press **Add a point**, and drag it. The top is 0 dB, and
  the bottom is silence.
- Below, each point has its moment and its level in figures, and the cross removes it.
- Between two points the level goes in a straight line. Before the first one and after the
  last one it stays as they are: one point alone lowers the whole sound.

It only goes down from the level of the cue, so what you [matched](#match-levels) stays safe.
The points belong to the file: in a loop, each pass has them again.

## Loops

**Add a loop** repeats what is between its start and its end, without a gap, a number of
passes or **until it is left**.

A cue can have several loops, one after another: the verse until the actor comes in, and
then the chorus until they sit down. The first loop takes all of the part, so make it
shorter before you add another. They are heard in order and none goes over another. A cue
plays up to 16.

To leave it, press **Leave loop** on the cue below, in what sounds, or prepare a
**Loop exit** cue for GO to fire. The pass in progress ends and the sound goes on
to what follows the loop, up to the next one if there is another. Each order leaves one
loop: the one that sounds, or the next one. That is how music waits for an actor and still ends as it
was composed. To bring in the next cue with the same GO, use
[Repeat until GO](cues.md#music-that-waits).

A cue that repeats all of its part has no fade out at the end of each pass, so that it
joins with its start.

## Trim silences

**Trim silences** moves the start and the end to where the file sounds. It is in the
details of an audio cue and in its part, in the details of a scene for all its cues, and
in the menu of the show for all of them. It only makes a part shorter and never cuts a
loop. **Undo** takes it back, also for all of them at once.

## Match levels

**Match level**, in the same places, gives each cue the level at which it is as loud as
the others, as loudness is heard and not as its peaks measure. What counts is the part
that the cue plays. No peak goes over full scale, so one with high peaks may stay lower.
A sound shorter than 0.4 seconds, or silent, is left as it is.

The audios that you **add** are matched by themselves, in Rehearsal, a moment after they enter.
A level that you already chose is not touched, nor are the cues of a show that you open. To add
them at 0 dB, turn it off in **Settings**.

It is a starting point: a thunder and a whisper should not be as loud. Match them, and
then lower by ear the ones that belong behind. How loud, and what counts as silence, are
in **Settings**.

![The settings of what is trimmed and matched](../images/guide/matching.png)

## The faders

Drag the cap, from anywhere on the fader: it moves with you from where it was, and a press
alone changes nothing. It holds at the ends and at 0 dB. **Ctrl** or **Shift** make it ten
times finer, two clicks on the cap bring it back to 0 dB, and the figure beside it can be typed.

## Files with more than two channels

A recording may keep each instrument in a channel of its own. In the window of the
cue, under **Level and outputs**, mark **Choose the channels of the file** and say which ones go to the **Left** and
to the **Right**. To hear one in the middle, mark it on both sides. Several on one side add
up, so lower the level of the cue if it is too much.

Without a choice, the file is reduced to stereo. To send each channel to its own output,
add the file once for each one, choose its channel and its output in each cue, and fire
them together with a group.

## Lowering the others

For a voice over a music, open the window of the cue that **speaks** and mark **Lower
the others while it sounds**, under **What it does to the others**. Say how much, how long they take to go down, and how long
to return.

It reaches all that sounds and all that starts meanwhile, and ends when the cue ends or
is stopped. Two cues that lower do not lower each other, and with several at once the
deepest counts. The fades of the music go on underneath.

## Listening while you prepare

In **Rehearsal** mode, a click on the waveform, or on the progress of a cue that
sounds, takes it there.

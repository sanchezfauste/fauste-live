# Outputs

A show has one or more **outputs** with a name: *Main*, *Effects*, *Stage*. A
new show has one, in stereo. **Outputs**, in the bar, adds and assigns them.

- In the details of each cue you choose how much of it goes to each output.
- In **Outputs** you choose through which device and channels each output leaves
  **on this computer**.

So the show does not depend on the sound card. In another theatre you only assign
the outputs again, and the cues stay as they are. To use a mixing desk with music
and effects on different channels, make two outputs and assign them to
channels 1–2 and 3–4 of the card.

An output that is not assigned sounds on the device of the system, so a show opens
anywhere and nothing is lost.

![The outputs of a show](../images/guide/outputs.png)

## A cue in several outputs

In the details of an audio cue, choose its outputs. Each one has:

- its **level**, when the show has more than one;
- its **balance**, if it has two sides: to one side, the other gets lower. Two clicks bring it
  back to the centre.

![The level and the outputs of a cue](../images/guide/cue-outputs.png)

## Moving a sound

A **Fade** cue can also change the **outputs** of a cue that sounds, each one with its level
and its balance: a car that crosses the stage, or music that goes from the hall to a radio on
the set.

1. Add a **Fade** for the sound, and choose its duration.
2. In **Outputs that change**, choose those that move. To take the sound from one place to
   another, put the first one at -∞ and the second one at 0 dB.
3. Untick **Change the level of the cue** if only the outputs change, and **Stop it at the
   end** if it goes on.

![The details of a fade](../images/guide/fade.png)

What you do not choose stays as it is. With **Equal power** the sound is as strong on the way
as at both ends.

## The level of an output, and trying it

Each output has a **level on this computer**, over that of every cue. Lower the whole
show, or only the effects, without touching a cue: it is not in the show, so another
theatre has its own. It can be changed in Show too, while it sounds.

It is the same level as that of the mixer.

**Try it** plays a tone in that output, on the left and then on the right: that is how you
know that each loudspeaker is where it should be. It works in Rehearsal, and any of the
stops ends it. Its level and its length are in **Settings**.

## The mixer

**Mixer**, in the bar, opens a strip for each output, side by side as in a mixing desk:

- its **fader**, with the scale in decibels. Drag it, press twice on it to go back to 0 dB,
  or type the figure under it;
- its **meter**, and over it the highest peak so far. Press that figure to start again;
- **Mute**, which silences the output and keeps its level. While it is muted, the bottom of the
  window says so, and **Check** too.

![The mixer, with two outputs](../images/guide/mixer.png)

It is a window that you can move, and GO and the keys go on working. It can be used in Show.
The levels and the mutes are of this computer, stay when you close, and are not in the show.

The faders and the mutes can also be [moved from a MIDI controller or by OSC](control.md#the-mixer).

## The meters

At the bottom of the window, each output has its level, in decibels below full scale, over a ruler
with more figures the more room there is. The white mark holds the last peak, and the figure is the highest one so far. If it turns red, the
sum of the cues went over full scale and the sound was cut: lower that output, or the
cues that sound together, and press the figure to start again.

## Listening in your headphones

To hear a cue before the audience does, choose **Your headphones** at the end of
**Outputs**: another device, or channels of the card that no output uses, such as 3–4.
Then press the headphones in the details of a cue, or under its waveform, where a click takes
the headphones to another moment. It works in both modes, and moves nothing of the show.

The application never sends it where an output sounds, nor to another device if the
headphones are unplugged. **STOP NOW** silences it too; **Fade and stop all** does not.

The same card may appear twice in the list, once through the system and once directly,
and the application cannot know that it is the same. Try it before the audience enters.

## Several devices

Outputs may be on different devices at once. Each device has its own clock, so two
long sounds may drift apart. What must stay together should use one device.

## Which device to choose

The sound system of the computer adds a delay to its shared devices, and Bluetooth
adds much more. **Outputs** tells what each one adds to GO, in amber if it is
much. For GO to answer at once, use a sound card with a cable and, if the list
offers it, its direct or exclusive entry.

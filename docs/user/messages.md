# Lights and other devices

A cue can send a message to another device: a lighting desk, a mixing desk, or another
program. One GO then brings the sound, the picture and the light.

Fauste Live does not control the lights. It says to your desk what to do, such as going to its
next cue, and your desk must be prepared to hear it by **MIDI** or **OSC**. Its manual says
which messages it takes.

## Say where they go

In **Settings**, under **Messages to other devices**:

- **Add an OSC destination** for a device on the network: write its IP address, such as
  `192.168.1.20`, and the port where it listens.
- **Add a MIDI destination** for one that is connected to this computer, and choose its
  output.

Give each one a name, such as *Lights*. The show only keeps the name, so on another computer
you say once where *Lights* is and every cue is right.

![A destination in the settings](../images/guide/destinations.png)

## Add a message

Press **Add**, **Message to another device**. In its details choose:

- **What is sent.** By OSC, an address such as `/cue/1/start` and, if it needs them, its
  arguments. By MIDI, a note, a control change, a program change, or a whole message in
  hexadecimal, which is how show control is written.
- **Destination:** one of yours.

![The details of a message cue](../images/guide/message.png)

**Send now** tries it without touching the list. It is only there in Rehearsal.

It is a cue like any other: it can wait, be in a [group](cues.md#cues-that-fire-cues) with a
sound, follow another cue, be in the [panel](panel.md) or have a time of the day. To fire the
light with the music, put **Continue** in the first of the two.

## When it is not sent

The sound never waits for a message, and GO always goes on. If one cannot be sent, a notice
says which and why, and so does the [report](show.md#the-report). One that could not leave
within a second is not sent late.

**Check** says which messages are not well written, have no destination on this computer, or go
to a MIDI output that is not connected.

What it cannot know is whether the other device heard it. OSC travels without an answer, so try
every message in the rehearsal, with the real desk.

## What does not send

**STOP NOW** and **Fade and stop all** send nothing: the light stays as it is. If you need
something else, prepare a cue for it in the panel.

On [Android](phone.md) messages are not sent. **Check** says so.

# Cues and GO

## GO and standby

GO fires the cue on **standby** and puts the next one there. The arrows up and
down choose another one, and **Put on standby** in its details does the same.
Changing the standby never changes what sounds. The list follows it, so that you always see
what comes next.

GO is made not to surprise:

- A second press by accident, closer than 0.3 seconds, is ignored.
- If the cue cannot sound, GO does nothing and the cue stays there, however many
  times you press. A notice says why. To go on, move the standby down.
- If the cue is still loading, it sounds as soon as it is ready.

## What a row says

Beside the name of each cue are its notes, as far as they fit, or only a sign of a sheet if there
is no room. Then come the signs of what it does: its wait, its [loops](sound.md#loops) with their passes (∞ until you leave it) and what
comes after it.

![The list: the red cue sounds, and the green one is on standby](../images/guide/list.png)

## The kinds of cue

Press **Add**:

| Cue | What it does |
|---|---|
| **Audio files…** | Plays a file. Several may sound at once |
| **Pictures and videos…**, **Text on the screen**, **Black screen** | What the [projector](projection.md) shows |
| **Fade** | Takes another cue up or down to a level, or [from one output to another](outputs.md#moving-a-sound), in a time. It can stop it at the end |
| **Stop** | Stops one cue, or everything |
| **Loop exit** | Lets a cue leave its [loop](sound.md#loops) at the end of the pass |
| **Wait** | Lasts a time and does nothing |
| **Group** | Fires several cues, at once or one after another |
| **Message to another device** | Tells the [lights or another program](messages.md) what to do |
| **Go to** | Takes the standby to another cue of the list |

A new fade, stop or loop exit acts on the cue that you have selected, and goes right after it,
or after its group. **Acts on**, in its details, changes it; a group can be chosen too, and then
it reaches all its cues. With no cue selected, a stop silences everything. In the row, a press on
the name at the right goes to that cue.

The menu of a cue, with the right button, adds these cues right under it.

![The menu of a cue](../images/guide/cue-menu.png)

A **wait** delays the cue after it: GO, five seconds, and the next one enters. To delay a
single cue, its own **Wait before it** is simpler.

Select a cue to see its details: number, name, notes, colour, level, and how much
of it goes to each [output](outputs.md). The notes of the cue on standby are seen
beside GO: write there when to press it.

![The details of a cue](../images/guide/details.png)

**Configure…** opens the window of an audio cue: its [waveform](sound.md), its level and
outputs, its picture if it is a video, and what it does to the others. Move it or make it
larger: it never covers GO or what sounds, and the keys still work. Select another cue and the
window shows that one.

## Cues that fire cues

In **Before and after**, each cue has:

- **Wait before it:** the time from GO until it starts.
- **After it:** nothing; **Continue**, which fires the next cue counting from the
  start of this one; **Follow**, counting from its end; or, in an audio cue,
  **At GO**, which [repeats it until GO](#music-that-waits).

The list has a column for each time: **Before**, **Duration** and **After**. The one that is
running fills as it goes, with the time that has passed inside. The arrow in **After** says
whether the next cue enters counting from the start of this one (↓) or from its end (⤓).

GO puts on standby the first cue that nobody will
fire. What is to come is seen with what sounds, with the time that is left
and a button to cancel it. If you stop a cue, what followed it is not fired.

![What sounds: a picture on the screen, the music, and the cue that will start by itself](../images/guide/sounding.png)

A cue of a chain that cannot sound is left out, with a notice, and the chain goes
on.

## Groups

A **group** fires several cues with one GO. Its cues are the rows under it, joined by a line
at the left, and GO does not fire them again on its way down the list.

To make one, [select several cues](#scenes) and press **Group**. Then:

- Drag a cue between those of the group and it is in; drag it out and it is not. **Take out
  of the group** does the same.
- With the group selected, what you add goes in it.
- The arrow of its row folds it, to see a long list at a glance. Folded, it says how many cues
  it holds and whether one of them sounds.
- **Ungroup** leaves the cues in the list. **Delete the group with its cues** does not.

In its details, choose how GO fires them. The row of the group has the sign of each way:

- **All at once:** each with its own wait. For a thunder with its rain.
- **One after another:** each cue enters when the one before ends. For the music before the
  doors open. It can have a **crossfade** between two sounds, and repeat a number of times or
  until you stop it. In what sounds, the group has a row of its own, with a button to go to
  its next cue and another to stop it.

![The details of a group](../images/guide/group.png)

In a show made with version 0.2.0 or earlier, the cues of a group may be in another part of the
list. The details of the group say so, and **Bring its cues inside** puts them under it.

**Add a cue to the group**, in its details, also takes the buttons of the panel, which stay
there.

## Music that waits

With **At GO** in **After it**, the cue goes round its last [loop](sound.md#loops), or all of
its part if it has none, until you press GO. Then:

1. The pass in progress ends, with what comes after the loop. If there are more loops, each
   one is heard once.
2. The cue on standby enters, on the very next sample if it is a sound without a wait.

Meanwhile GO says that it will bring the next cue in now, and the standby shows how long
is left. If the stage cannot wait, press GO again: the next one enters at once and the
music fades out. Either way it is fired only once. Moving the standby cancels its entry,
but not the end of the loop.

## One music in place of another

**Stop the others when it starts**, in the window of an audio cue, fades out the rest of
the list as it enters. The panel is not touched unless you mark it.

## Pausing

**Pause all**, or the key P, leaves everything where it is, also what waits to start. The
same button makes it go on. Each cue that sounds has its own pause in its row. While
something is paused a notice says so, and GO still fires the next cue. Nothing goes on by
itself.

If the scene lasts longer than the music, press **once more** (the arrows with a 1) in what sounds: when
it reaches its end it begins again, without a gap, and the button goes back by itself. Press it
again before the end if it is not needed any more.

## Not tonight

Press **Turn off** in the details of a cue and it stays in its place, dimmed, but GO passes
over it. If it was in a chain, the times of the others do not change. **Check** names the
cues that are off, so that none is forgotten.

## Jumps

When the standby would reach a **Go to** cue, it goes to its target. It needs no GO. It is
how a part of the list begins again. The arrow down passes over it without
following it, to go on with the show.

## At a time of the day

A cue can be fired by the clock of the computer: mark **Fire it at a time of the day** in
its details. It happens once a day and only in **Show**.

- What comes next is always seen with what sounds, with the time that is left and a button to cancel it
  for that day.
- If it is the cue on standby, the standby moves on. A GO in the two seconds after is
  ignored, because you were about to press it.
- One that GO already fired that day is not fired again.
- **It is never fired late.** If its file was not ready, everything was paused or the
  computer slept, a notice says so, and you decide.
- If you open a show that is already in Show, a notice asks before the times are active.

## Scenes

A **scene** is a title that holds the cues under it, and other scenes: act 1,
scene 1.2. The triangle folds it. GO does not see scenes: it goes from cue to cue.

A new cue takes the next number of its scene. The numbers that exist never change
by themselves, because they may be in your script. **Renumber** changes them when
you ask.

## Fewer steps

- **Several cues at once:** Ctrl+click (⌘ on macOS) adds a cue to what is selected, Shift+click
  all those up to it, and Ctrl+A every one that is seen. Then move, duplicate, turn off, colour
  or delete them together, trim and match their sounds, or paste settings on all. Each is one step to undo. If one of them
  sounds, none is deleted. In a copy of a sound and its fade, the new fade acts on the new sound.
  **Select several**, in the menu of a row, does it without the keyboard.
- **Duplicate**, or Ctrl+D, puts a copy after the cue that is selected. The copy has no
  time of the day.
- **Copy its settings** keeps those of a cue. In the details of another cue, or of a scene for
  all of its cues, choose which ones to paste, such as its level or its fades.
- **Find**, or Ctrl+F, looks in the numbers, names, notes and files, of the list and of the
  panel. It never moves the standby.

## Undo

Ctrl+Z (⌘Z on macOS) undoes, and Ctrl+Shift+Z does it again. They only touch
editing: never GO, a stop or what sounds. A cue that sounds cannot be deleted.

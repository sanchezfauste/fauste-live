# Cues and GO

## GO and standby

GO fires the cue on **standby** and puts the next one there. The arrows up and
down choose another one, and **Put on standby** in its details does the same.
Changing the standby never changes what sounds.

GO is made not to surprise:

- A second press by accident, closer than 0.3 seconds, is ignored.
- If the cue cannot sound, GO does nothing and the cue stays there, however many
  times you press. A notice says why. To go on, move the standby down.
- If the cue is still loading, it sounds as soon as it is ready.

## The kinds of cue

Press **Add**:

| Cue | What it does |
|---|---|
| **Audio files…** | Plays a file. Several may sound at once |
| **Fade** | Takes another cue up or down to a level, in a time. It can stop it at the end |
| **Stop** | Stops one cue, or everything |
| **Loop exit** | Lets a cue leave its [loop](sound.md#loops) at the end of the pass |
| **Wait** | Lasts a time and does nothing |
| **Group** | Fires several cues at once |

Select a cue to see its details: number, name, notes, colour, level, and how much
of it goes to each [output](outputs.md). The notes of the cue on standby are seen
beside GO: write there when to press it.

## Cues that fire cues

In **Before and after**, each cue has:

- **Wait before it:** the time from GO until it starts.
- **After it:** nothing; **Continue**, which fires the next cue counting from the
  start of this one; or **Follow**, counting from its end.

A sign joins the rows of a chain. GO puts on standby the first cue that nobody will
fire. What is to come is seen below, in **WAITING**, with the time that is left
and a button to cancel it. If you stop a cue, what followed it is not fired.

A cue of a chain that cannot sound is left out, with a notice, and the chain goes
on.

A **group** fires its cues at once, each with its own wait. GO does not fire them
again on its way down the list.

## Scenes

A **scene** is a title that holds the cues under it, and other scenes: act 1,
scene 1.2. The triangle folds it. GO does not see scenes: it goes from cue to cue.

A new cue takes the next number of its scene. The numbers that exist never change
by themselves, because they may be in your script. **Renumber** changes them when
you ask.

## Undo

Ctrl+Z (⌘Z on macOS) undoes, and Ctrl+Shift+Z does it again. They only touch
editing: never GO, a stop or what sounds. A cue that sounds cannot be deleted.

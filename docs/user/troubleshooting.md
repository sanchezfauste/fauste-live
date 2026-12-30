# Troubleshooting

Nothing plays by itself after a failure. That is never the way back: GO is. The only
exception is a cue with a [time of the day](cues.md#at-a-time-of-the-day), if you had gone to
Show before.

| What you see | What happens | What to do |
|---|---|---|
| **A device is not there** | The show goes on without sound on it. GO works as always | Connect it again. The sound returns where it should be. Or press **Send to another output** in the notice |
| **The window closes by itself** | The sound goes on. Another window opens in a moment | Nothing |
| **The window does not answer** | The sound goes on | Open Fauste Live again: the new window takes its place |
| **The sound engine ended** | What sounded stops. Another one starts, with the show as it was and the same cue on standby | Press GO, or in Rehearsal take the cue to its place |
| **A cue cannot sound** | GO does nothing on it | Move the standby down to skip it, or find its file from the notice |
| **GO does nothing, and what sounds is paused** | GO fires the cue on standby. It does not make what is paused go on | Press **Resume** |
| **A cue was not fired at its time** | It was not ready, everything was paused, or the clock jumped over it | Press GO on it if it is still needed |
| **The screen of the projection is not there** | The sound goes on. The picture never goes to another screen | Look at the cable. The picture returns by itself |
| **The projection fails again and again** | It is not started any more. The sound goes on | Choose its screen again in **Settings**, and look at the driver of the graphics card |
| **… is not seen on the screen** | What was there stays | See if the file opens in another program. For videos, look for [FFmpeg](projection.md#before-you-start) in **Settings** |
| **A message is not sent** to its destination | The sound and the list go on. The other device did not hear that message | Do it by hand on that device. Look at its cable, and at its destination in **Settings** |
| **The show is not being saved** | The show goes on, and a copy is kept in another folder | Make room or connect the drive. It tries again by itself |

## No sound

1. Is something in **SOUNDING**, and does its meter move? If not, look at the level
   of the cue.
2. Does the meter of the output move? If it says **muted**, open the **Mixer** and press **Mute**.
   If not, the cue does not go to that output, or its fader is down.
3. If it moves, look at the device and the channels in **Outputs**, and then at the
   volume of the system, the cable and the desk.

## Clicks or gaps

Close other programs, and in **Settings** raise the **Buffer** to 512 or 1024. It
takes effect the next time that you open the program. GO answers a little later.

If a notice says that the system gives no priority to the sound, on Linux your user
needs permission for real time: installing `rtkit` is enough on most desktops.

## Telling the author

Open an [issue](https://github.com/sanchezfauste/fauste-live/issues) with what you
did, what happened, and the files of the `logs` folder ([where](data-and-backups.md#the-folders-of-the-application)). They
have the names of your cues and files: look at them before you send them. Nothing is
ever sent by itself.

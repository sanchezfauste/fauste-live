# Pedals, pads and other programs

The show can be fired from outside the computer keyboard. It is off until you turn it on
in **Settings**, under **Control from outside**, and it also works with the window closed.

## MIDI

1. Mark **Listen to MIDI controllers**. The ones that are connected are named below.
2. Press the button beside what you want to do, and then the pedal, the pad or the key of
   your controller. While it waits, that press does nothing to the show.

Each button of the [panel](panel.md) can have its own. One message does one thing: if you
teach it again somewhere else, it leaves the first place.

If a controller is unplugged, a notice says so. Plug it again and it works at once.

## OSC

Mark **Listen to OSC from other programs** and send to the UDP port that it shows:

| Address | What it does |
|---|---|
| `/fauste/go` | GO |
| `/fauste/stop` | Fade and stop all |
| `/fauste/panic` | STOP NOW |
| `/fauste/black` | Leaves the [screen](projection.md) in black. The sound goes on |
| `/fauste/pause`, `/fauste/resume` | Pause all, and go on |
| `/fauste/next`, `/fauste/previous` | Move the standby |
| `/fauste/standby` with a number, such as `2.1` | Puts that cue on standby |
| `/fauste/panel/1` | The first button of the panel, and so on |

A first argument of 0 is a button that is released, and does nothing.

Only programs on this computer are heard. **Also from other devices on the network** opens
it to all of them, without a password: use a network that only you control.

The other way round, a cue can [send messages](messages.md) to other devices.

## What they cannot do

What comes from outside follows the same rules as you: two GO too close are one, and a
cue that is not ready does not fire the next. It cannot change the show. An order that
arrives more than a second late is discarded, unless it is one that stops.

# MIDI and OSC (`fl-control`)

What arrives by MIDI and OSC, as orders for the show (spec §4.17), and the messages that its
cues send ([spec of Phase 10](../superpowers/specs/2026-12-29-phase10-messages-design.md)). It
runs in the engine process, so a pedal works without a window.

## What arrives

| Module | Content |
|---|---|
| `midi` | Bytes to presses: what is a press and what is a release (R62) |
| `osc` | Datagrams to orders. They come from anybody: `fuzz/fuzz_targets/osc.rs` |
| `inputs` | The MIDI inputs, of the system or of a test |
| `worker` | The thread that opens and closes inputs and the port, and looks again every second |

A message goes through a bounded queue to the host, which turns it into a `Command` with
the moment when it arrived (`command_of` in `fl-app/src/host.rs`). An order older than a
second is discarded, unless it stops (R64). From there it is a command of the operator, with all the rules
of the model.

## The faders of the outputs

`Order::Output` has the place of an output and a `Strip`: a level, a mute or the travel of a
controller. A controller that is taught as a fader is told at each message, and not as a press
(`moved` in `worker`), except while a message is to be learnt. The host finds the output, and
`Director::set_strip` changes the patch. There, `Pickup` of `fl-model` holds a controller until it
passes by the level (R164): only the director knows the level at that moment. A level that comes
late is still set, because it says how it must be; a mute that turns is not.

## Learning

The window sends `ToEngine::Learn(true)`, and the next press comes back as
`ToInterface::Learnt` in place of doing anything. The window waits 25 seconds and the
engine 30, so that a press meant to be learnt never fires.

## What is sent

| Module | Content |
|---|---|
| `outputs` | The MIDI outputs, of the system or of a test. Their names lose the numbers that Linux gives them each time |
| `outlet` | The threads that send |

```text
director ── try_send ──▶ queue ──▶ fl-messages ──▶ one fl-message-out for each destination
                                       ▲
                       fl-outputs ─────┘ which MIDI outputs there are, every second
```

- The director never waits: with a full queue the message is lost, and told (R131).
- Every call to the system that may hang is in a thread that nobody waits for. A device that
  hangs only holds its own messages, and those older than a second are discarded (R132).
- `MessageCue::way` in `fl-model` says where a message goes in this computer, or its `Fault`.
  The check, the window and `outlet` ask the same function, so they cannot disagree.
- The queue is of the host. If `outlet` falls, the host starts another one on it.
- What was not sent comes back as `Told`, and the host makes a notice and a row of the report.
- An application on Linux sees its own ports. Those that begin with its name are neither heard
  nor offered (R134).

## Trying it

`cargo test -p fl-control --test it system_are -- --ignored` plugs a virtual port in the
MIDI of the system. A real datagram on Linux:

```sh
printf '/fauste/go\0\0,\0\0\0' > /dev/udp/127.0.0.1/9000
```

`cargo test -p fl-control --test it outputs_of_the_system -- --ignored` sends to a virtual port
of the system.

Not tried: Windows and macOS with a real controller, nor sending to a real desk. On macOS the list of inputs may not
change while the application runs, because the system tells it through the main thread.

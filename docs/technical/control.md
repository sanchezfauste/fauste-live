# Control from outside (`fl-control`)

What arrives by MIDI and OSC, as orders for the show (spec §4.17). It runs in the engine
process, so a pedal works without a window.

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

## Learning

The window sends `ToEngine::Learn(true)`, and the next press comes back as
`ToInterface::Learnt` in place of doing anything. The window waits 25 seconds and the
engine 30, so that a press meant to be learnt never fires.

## Trying it

`cargo test -p fl-control --test it system_are -- --ignored` plugs a virtual port in the
MIDI of the system. A real datagram on Linux:

```sh
printf '/fauste/go\0\0,\0\0\0' > /dev/udp/127.0.0.1/9000
```

Not tried: Windows and macOS with a real controller. On macOS the list of inputs may not
change while the application runs, because the system tells it through the main thread.

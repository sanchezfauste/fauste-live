# The processes (`fl-link`, `fl-app`)

`fauste-live engine` has the show, the sound, the saving and the log.
`fauste-live` opens the [window](interface.md), and `fauste-live console` a
text interface for tests and terminals. The engine and the interface can start
each other. The engine also starts the one that [projects](projection.md).

## Finding each other

1. The engine takes `engine.lock`, which the system releases however the
   process ends. A second engine leaves at once.
2. It listens on a Unix socket or a Windows pipe, and writes its address and a
   random token in `engine.json`, which only the user can read.
3. The interface reads that file and says hello with its version and the
   token. If nobody answers, it starts an engine and tries again.

An engine that is ending may drop the call, and one that is starting may not
have written its token yet: the interface tries again for 20 seconds.

Neither opens a network port. Each process is in a group of its own, so
interrupting a terminal does not reach the other.

## Talking

A message is its length in 4 bytes and JSON, up to 64 MiB. Every connection
has a thread that reads and one that writes.

- `Server::send` never waits. What a slow interface has not taken is kept: the
  last show, the last state and the last 256 notices (P7).
- A GO says how long ago it was pressed, because clocks are not shared.
- An interface that leaves says so. Without a goodbye, it fell. One that
  panics says nothing.

## The host

The main thread of the engine process joins the director, the saver and the
link. It looks at the engine every 33 ms while an interface is open or
something sounds; a message wakes it at once. Reading a show and listing the
devices happen on other threads.

## When something falls

| | What happens |
|---|---|
| The interface dies | The sound does not notice. The engine starts another of the same kind, up to `interface.max_restarts` in `interface.restart_window_secs` (P3) |
| The interface freezes | Starting the application again pings it. Without an answer in `interface.unresponsive_ms`, the new one takes its place, and what the old one had to say is ignored: an old GO never sounds (P4) |
| It answers | It comes to the front, and the new one leaves |
| The engine dies | The interface starts another. The show and the standby cue return from `session.json`, and nothing sounds (P6) |
| The projection falls or hangs | The engine starts another ([Projection](projection.md#when-something-falls)) |
| The saver falls | It is started again and writes the whole show |
| The director falls | The engine process ends, as if it had died |

Closing (P5) silences, saves, says goodbye and ends. The engine
removes `engine.json` when it closes, and cannot when it dies. An interface
that had an engine, or that the engine started, only starts another one if
that file is still there: closing is never undone.

## Inside a service

On Android the system holds the engine ([Android](mobile.md)). `host::run_with` takes an
`Outside`: it tells who holds it whether the show needs the device, and hears that
another application took the sound or that the output was unplugged. The engine then
starts no interface.

## Tests

`crates/fl-app/tests/processes.rs` starts, kills and freezes real processes,
with `FAUSTE_LIVE_BACKEND=null` so that no sound card is needed.

## Awake

`awake.rs` asks the system not to sleep while the show is in Show, or something
sounds, waits or is projected (A1), and lets it go a minute later. A thread asks, because the
system may take long to answer. When it refuses, the log says why and, in Show,
the interface warns.

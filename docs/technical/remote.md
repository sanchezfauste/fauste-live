# Control from another device (`fl-link/src/remote`)

A phone or a second computer controls the show over the local network (spec §4.18). The
engine process listens, so no window is needed on the computer.

| Module | Content |
|---|---|
| `code` | The code, and the computer that a device remembers. Both files are of the user only |
| `channel` | The encrypted channel |
| `server` | The door and one pair of threads for each device, for the engine |
| `client` | The side of the device, for its window |

In `fl-app`, `remotes.rs` opens and closes the door for the host, and `ui/window.rs` keeps the
screen of the other computer over that of the device.

## Who enters

The channel is `Noise_NNpsk0_25519_ChaChaPoly_BLAKE2s`, with the library `snow`. The key that
both have (`psk0`) is the code: 16 letters, 80 bits, too many to be tried even with what was
captured. Each connection has keys of its own. A greeting that was captured and is sent
again gets an answer that is of no use: nobody has entered until the first message with
the new keys arrives.

Before that, a connection can send 1 KiB, has three seconds for each read, and there are at
most 16 of them.

## What each one says

The computer sends the messages of the window that a device needs (`is_for_devices`), with
the same `Outbox`: of the show and the state only the last one waits, so a slow device
delays nobody. A device sends orders, and only those of `is_allowed`. A command that is new
in the model is refused until it is added there.

## The age of an order

Clocks are not compared. The computer sends a numbered beat every 250 ms and remembers when.
An order carries the number of the last beat and how long after it the operator pressed.
The beat arrived after it was sent, so `sent + after` is never later than the press: a slow
network can make an order look older, never newer. The host discards those of more than a
second, except the stops (`is_late`), and tells the device.

After three seconds without a word each side closes the connection. What was not written
is lost with it, and the next connection starts with nothing to send.

## Trying it

`FAUSTE_LIVE_HOME` gives two of them on one computer: turn it on in one and control it from
the other at `127.0.0.1`. From an emulator of Android the computer is `10.0.2.2`.

Tried by hand on an emulator: entering, a GO, the engine stopped with `SIGSTOP` while GO was
pressed twice (none sounded afterwards), coming back by itself, and the same after opening
the application again. **Not tried:** a real phone, a real wireless network, and the
firewalls of Windows and macOS.

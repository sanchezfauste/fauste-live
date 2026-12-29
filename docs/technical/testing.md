# Testing

`cargo test --workspace` needs no sound card or display.

| Kind | Where | What it proves |
|---|---|---|
| Rules | `fl-model/tests` | One test per rule of the spec, named after it, and random sequences that keep the invariants |
| Sound | `fl-engine/tests` | Every sample, on the Offline device, with the time in the hands of the test |
| Files that fail | `fl-engine/tests/it/files.rs` | Cut while they sound, damaged, or on a disk that does not answer |
| Load | `fl-engine/tests/it/load.rs` | 64 voices on four outputs, sample by sample; ten minutes of random operation with devices lost and returned |
| Files of the show | `fl-store/tests` | Backups, damage, newer versions, folders that refuse |
| Processes | `fl-app/tests/processes.rs` | Real processes that are killed and frozen. `FAUSTE_LIVE_BACKEND=null` has no sound card; `record` also writes what is played to the file in `FAUSTE_LIVE_RECORD`, so that a test compares every sample |
| Service | `fl-app/tests/outside.rs` | The engine inside a service: it stays, it says what it does, its output does not jump (N1 to N7) |
| Network | `fl-link/tests/it/remote.rs` | Real sockets, with a wire in the middle that holds what a device says; wrong codes, captured greetings, a device that does not read |
| Messages | `fl-control/tests/it/outlet.rs` | Outputs that hang, go and return, and real datagrams |
| Projection | `fl-app/tests/projection.rs` | The real process on a virtual screen, by its pixels: what is seen, loops, falls. It needs `Xvfb`, and `ffmpeg` for the videos: without them it is left out, unless `FAUSTE_LIVE_NEEDS_SCREEN` and `FAUSTE_LIVE_NEEDS_FFMPEG` say that they must be there, as in CI |
| Window | `fl-app/tests/screen.rs` | The whole screen, by the names of its controls |
| Untrusted data | `fuzz/` | Show files, messages of the link and of other devices, and OSC |

## On demand

```sh
# eight simulated hours, under a minute; the memory must not grow
cargo test --release -p fl-engine --test it eight_hours -- --ignored
# GO on a real device while 64 long files sound
cargo run --release -p fl-engine --example go_latency -- --voices 64
# two hours on a real device, in silence; it ends with GOOD or NOT GOOD
cargo run --release -p fl-engine --example soak -- --minutes 120
# any bytes as a show; CI does it every night
cd fuzz && mkdir -p corpus/show_file && cargo +nightly fuzz run show_file corpus/show_file seeds/show_file -- -max_total_time=60
```

`fuzz` needs `cargo install cargo-fuzz --locked` and a nightly toolchain.

## Disk space

Cargo never deletes what it built before, and `target/` grows by gigabytes a
day. `scripts/prune_target.py` deletes the executables and incremental caches
that no build has written for an hour, and all that belongs to crates that no
build has used for two days. It touches nothing else, and what is missing is
built again when it is needed. `--minutes` and `--days` change the times.

With the git hooks on, `pre-push` runs it when `target/` is over 10 GB.

## What is not proved

- Two real hours on a real device, which each release needs. The last ones, on 2026-12-24 on
  one Linux computer: 1667 GOs, no xruns, no blocks without file, memory stable.
  0.1.0 went out without repeating them on its last changes, and says so in the README.
- Android on a real phone. On an emulator it was tried by hand ([Android](mobile.md#trying-it)).
- The messages of the cues with a real lighting or mixing desk, and by MIDI on Windows and
  macOS.
- The projection on a real projector, on Windows and macOS, and for hours.
- Load and latency on Windows, macOS and small computers.
- A full disk. It takes the path of any error of writing, which is tested with
  a folder that refuses.

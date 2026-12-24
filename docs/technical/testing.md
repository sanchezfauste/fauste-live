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
| Window | `fl-app/tests/screen.rs` | The whole screen, by the names of its controls |
| Untrusted data | `fuzz/` | Show files, messages of the link, and OSC |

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

## What is not proved

- Two real hours on a real device, which each release needs.
- Android on a real phone. On an emulator it was tried by hand ([Android](mobile.md#trying-it)).
- Load and latency on Windows, macOS and small computers.
- A full disk. It takes the path of any error of writing, which is tested with
  a folder that refuses.

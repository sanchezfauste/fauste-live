# Latency of GO

The objective (spec §8) is **under 30 ms at the 99th percentile** from the key
to the sound, on a direct output at 48 kHz with 256 frames.

## How it is measured

```sh
cargo run --release -p fl-engine --example go_latency -- --list
cargo run --release -p fl-engine --example go_latency -- --backend <id> --device <id>
```

It fires 1000 GOs of a silent file through the whole engine, at a different
moment of the block each time.

- **Key to director:** from the command to the director's thread.
- **Key to first block:** until the callback starts to render the cue.
- **Added by the device:** what the audio system reports. Nothing here checks
  it: that needs the loop-back recording.

## Results

2026-12-24, Linux 7.0 (Ubuntu 26.04), Intel Core i9-13900HK, a USB sound card
**through the sound server**. The computer was in normal use.

| Buffer asked | | p50 | p95 | p99 | max |
|---|---|---|---|---|---|
| 256 frames | Key to director | 0.02 | 0.06 | 0.36 | 7.99 |
| | Key to first block | 2.73 | 5.21 | 6.17 | 8.75 |
| | Added by the device | 29.33 | 29.33 | 29.33 | 29.33 |
| | **Key to sound** | **32.05** | **34.52** | **35.50** | **38.08** |
| 128 frames | Key to director | 0.02 | 0.14 | 0.96 | 2.47 |
| | Key to first block | 2.60 | 5.12 | 5.54 | 8.13 |
| | Added by the device | 29.00 | 29.02 | 29.02 | 29.02 |
| | **Key to sound** | **31.50** | **34.13** | **34.56** | **37.13** |

Milliseconds. No underruns, and no file arrived late.

The engine adds about 6 ms at the 99th percentile. The rest is the sound
server, which keeps its own buffer whatever is asked. A shared output is
outside the objective (L3).

## Pending

The objective is **neither met nor missed yet**: it is about direct outputs,
and none has been measured.

- A direct output on Linux. The card of this computer did not open: probably
  the sound server was using it.
- Windows and macOS.
- The loop-back recording through a cable, on each system.

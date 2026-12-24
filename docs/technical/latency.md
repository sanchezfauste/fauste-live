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
| 256 frames | Key to director | 0.02 | 0.11 | 1.03 | 2.36 |
| | Key to first block | 2.65 | 5.16 | 5.49 | 9.25 |
| | Added by the device | 29.31 | 29.31 | 29.31 | 29.31 |
| | **Key to sound** | **31.67** | **34.37** | **34.67** | **38.57** |
| 256 frames, through its ALSA interface | Key to director | 0.02 | 0.35 | 2.00 | 3.47 |
| | Key to first block | 2.82 | 5.37 | 7.56 | 14.37 |
| | Added by the device | 29.15 | 29.15 | 29.15 | 29.15 |
| | **Key to sound** | **30.76** | **34.44** | **35.72** | **43.52** |
| 128 frames | Key to director | 0.02 | 0.14 | 0.96 | 2.47 |
| | Key to first block | 2.60 | 5.12 | 5.54 | 8.13 |
| | Added by the device | 29.00 | 29.02 | 29.02 | 29.02 |
| | **Key to sound** | **31.50** | **34.13** | **34.56** | **37.13** |

Milliseconds. One underrun in the ALSA run, none in the others. No file
arrived late.

With 64 long files sounding at once (`--voices 64`, 400 GOs, 256 frames) the
same device gave 31.48, 34.18, 34.55 and 34.76 ms from key to sound, with no
underrun and no file late: the load does not delay GO.

The engine adds 5 to 8 ms at the 99th percentile. The rest is the sound
server, which keeps its own buffer whatever is asked. A shared output is
outside the objective (L3).

### What the sound server decides

Later the same day, on the same computer and with nothing changed in the engine:

| Buffer asked | | p50 | p95 | p99 | max |
|---|---|---|---|---|---|
| 256 frames | Key to first block | 10.47 | 17.33 | 19.09 | 20.98 |
| | Added by the device | 64.98 | 65.60 | 65.60 | 65.60 |
| | **Key to sound** | **75.55** | **82.38** | **84.17** | **86.58** |

The server was working in blocks of 1024 frames, the least that its configuration in
this distribution allows (`default.clock.min-quantum`), whatever is asked. The earlier
figures correspond to smaller blocks; why it used them then is not known. So with a
shared output the delay may more than double from one day to another, and *Outputs*
tells the one of each device, in amber above `output.warn_delay_ms` (L2, L3).

## Pending

The objective is **neither met nor missed yet**: it is about direct outputs,
and none has been measured.

- A direct output on Linux. The card of this computer did not open: probably
  the sound server was using it.
- Windows and macOS.
- The loop-back recording through a cable, on each system.

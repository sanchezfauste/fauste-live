# Phase 2, Plan 4: Files with More than Two Channels

**Goal:** a cue plays the channels that the operator chooses of a file with more than
two.

**Spec:** [design](../specs/2026-12-24-fauste-live-design.md) §4.12 (R50).

**Approaches considered:** every channel of the file as a send of its own (the mixer,
the levels and the memory of all the cues would grow for a rare file); splitting the
file when it is added (it changes what the operator has); choosing which channels make
the two sides, in the decoder. The last one.

## Tasks

- [x] Fauste Core: `FileDecoder::choose_channels`, `MAX_CHANNELS`, and its admission
      rule, widened by the maintainer.
- [x] Model: `Channels`, `AudioCue::channels`, `Problem::ChannelsIgnored`.
- [x] Engine: the choice reaches the head, the tail, the passes of a loop and the
      waveform.
- [x] Interface: the channels in the details of the cue, only for files that have more
      than two.
- [x] Documentation and pull request.

## Rulings during the work

- Ruling: a choice that the file does not have is ignored, and with nothing left the
  file plays in stereo — a wrong sound is noticed and mended, a silence in a show
  is not — if wrong, the check before the show says it anyway.
- Ruling: only the channels that Fauste Core can play are offered (32) — one after them
  would be silent — if wrong, it is a constant there.
- Ruling: final review by the author, without a fresh reviewer.

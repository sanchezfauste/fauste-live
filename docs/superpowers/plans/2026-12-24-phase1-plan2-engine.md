# Fauste Live Engine Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `fl-engine`: it plays the show of `fl-model` on real devices, survives the loss of a device, and measures the latency of GO.

**Architecture:** The `Director` owns `Live`, the patch and one `Bus` per device. A preparer thread decodes the start of the next cues; feeder threads keep the rest ahead of the sound. A `Mixer` per device renders with no locks to wait for, no allocation and no I/O. Everything can be driven by hand, without threads, for sample-exact tests.

**Tech Stack:** Rust 1.98.1, Fauste Core v0.2.0 (`fc-backends`, `fc-decode`, `fc-dsp`), rtrb, crossbeam-channel, assert_no_alloc.

**Spec:** `docs/superpowers/specs/2026-12-24-fauste-live-design.md` (§3.3, §4.5, §4.6, §5, §8)

## Global Constraints

- The callback never allocates, frees, locks (only `try_lock` on its own mixer), logs, does I/O or panics.
- A file can only damage its own cue (P9): decoding runs under `catch_unwind`.
- Every tunable value is a `Config` field with a default and a range.
- Fauste Core by tag; `[patch.crates-io]` repeats `symphonia-format-mkv`; `deny.toml` allows only that git source.

## Review Focus

- A long file is fired and the disk is slow: silence and a counter, never a stuck voice or an old block repeated. (Task 2)
- The same long cue is fired twice in a row: the second time it needs its start again, and says so instead of playing from the middle. (Task 4)
- A device disappears in the middle of a fade and returns after it: the fade has ended. (Task 5)
- A file shorter than the de-click, or empty: it ends cleanly. (Task 2)
- Panic with 64 voices: silence within `declick_ms`, whatever the queues hold. (Task 2)

---

### Task 1: Configuration and dependencies

**Interfaces — produces**, in `fl-model`: `Config.output { sample_rate: 48000 (8000–384000), buffer_frames: 256 (16–8192) }`, `Config.preload { cues: 8 (1–100), head_secs: 2 (1–30), whole_secs: 30 (0–600), buffer_secs: 5 (1–60), memory_mb: 1024 (64–65536) }`, `Config.engine.feeders: 2 (1–16)`.

### Task 2: The mixer

**Files:** `crates/fl-engine/src/{clip,mixer}.rs`, `tests/it/mixer.rs`

**Interfaces — produces:**
- `Clip { head: Arc<[f32]>, tail: Option<Tail> }`, stereo at the rate of the device. `Tail` is the reading end of a ring and a flag that says that the file has ended.
- `Pan = Box<[[f32; 2]]>`: gains of left and right into each channel of the device.
- `Mix::{Start { voice, clip, level, pan, shared, delay, skip }, Level { voice, to, frames, curve, stop }, Stop { voice, frames }, Pan { voice, pan }, Silence}`
- `Shared`: atomics that the callback writes and the director reads: `position` in frames, `started` (nanoseconds from the engine's epoch), `ended`, `starved` blocks.
- `Mixer::new(channels, max_voices, declick_frames, epoch) -> (Mixer, MixerHandle)`; `Mixer::render(&mut self, out, channels)`; `MixerHandle::send(Mix) -> Result<(), Mix>`, `collect(&mut self)` frees what the mixer gave back, `peaks()`.

A voice has a level, a stop ramp and a pan, multiplied. A stop only goes down. A new pan is reached in the de-click time. What leaves the mixer goes to a return queue; while that is full, the voice waits in silence.

- [x] Tests: `a_voice_plays_every_sample_once`, `the_head_and_the_tail_join_without_a_gap`, `voices_add_up`, `a_fade_starts_from_the_level_of_the_moment`, `a_fade_that_stops_ends_the_voice_on_its_last_frame`, `a_stop_during_a_fade_only_goes_down`, `silence_ends_every_voice_within_the_declick`, `a_mono_output_gets_both_sides_at_half`, `a_new_pan_is_reached_without_a_jump`, `a_starved_voice_is_silent_counts_and_goes_on`, `an_empty_clip_ends_at_once`, `rendering_never_allocates` (every kind of command, with voices that end inside), `a_delayed_start_is_exact`, `skipped_frames_are_not_heard`.

### Task 3: Reading files

**Files:** `crates/fl-engine/src/reader.rs`, `tests/it/reader.rs`

**Interfaces — produces:**
- `prepare(job: &Job) -> Result<(Clip, Option<Feed>), String>`, `Job { file, rate, from_secs, head_secs, whole_secs, buffer_secs }`. It never panics.
- `Feed::step(&mut self) -> FeedState::{Fed, Full, Done}`.
- `Readers::spawn(feeders) -> Readers`; `Readers::by_hand() -> Readers`, whose `run()` does all the pending work on the caller's thread. `submit(key, job)`, `finished() -> Vec<(Key, Result<Clip, String>)>`.

- [x] Tests: `a_short_file_is_whole_in_memory`, `a_long_file_is_head_plus_tail_and_loses_nothing`, `another_rate_is_converted_with_the_exact_length`, `a_start_in_the_middle_is_exact`, `a_missing_file_is_an_error`, `a_file_that_is_not_audio_is_an_error`, `a_truncated_file_plays_what_it_has`, `a_feed_stops_when_the_clip_is_dropped`.

### Task 4: The director

**Files:** `crates/fl-engine/src/{bus,director}.rs`, `tests/it/{support,director}.rs`

**Interfaces — produces:**
- `Director::new(live, patch, config, backends: Vec<Arc<dyn AudioBackend>>, readers) -> Director`
- `apply(&mut self, command, asked: Instant)`, `select(Option<CueId>)`, `set_patch(Patch)`, `tick(&mut self, now: Instant)`, `take_notices() -> Vec<EngineNotice>`, `state() -> State`
- `State { standby, waiting, media, voices: Vec<VoiceState { cue, position_secs }>, outputs: Vec<OutputState { output, device, lost, assigned, peaks }>, last_go: Option<GoTiming> }`

- [x] Tests: `go_sounds_in_the_next_block`, `the_standby_and_the_next_cues_are_prepared_and_no_more`, `the_selected_cue_is_prepared_too`, `a_long_cue_fired_again_needs_its_start_again`, `a_short_cue_is_always_ready`, `a_broken_file_is_a_broken_cue_and_the_others_play`, `two_outputs_reach_their_own_channels`, `an_output_with_no_patch_plays_on_the_default_device`, `a_cue_on_two_devices_sounds_on_both`, `the_memory_limit_never_leaves_out_the_standby`, `fade_and_stop_cues_reach_the_sound`.

### Task 5: A lost device

- [x] Tests: `r22_the_show_goes_on_in_silence`, `r22_other_devices_are_not_affected`, `r22_go_works_while_the_device_is_lost`, `r23_the_state_names_the_device_and_its_outputs`, `r24_the_sound_returns_where_it_would_be`, `r25_nothing_moves_to_another_device_by_itself`, `r25_send_elsewhere_moves_the_sound_in_place`, `a_fade_ends_while_the_device_is_lost`, `a_missing_device_at_the_start_counts_as_lost`.

### Task 6: The thread and the measurement

**Files:** `crates/fl-engine/src/engine.rs`, `examples/go_latency.rs`, `docs/technical/{engine,latency}.md`

**Interfaces — produces:** `Engine::spawn(director) -> Engine`; `send(Message)`; `state() -> Arc<State>`. The thread waits for messages; it wakes by itself every 10 ms only while something sounds, loads or is lost, and every 250 ms otherwise.

- [x] `go_latency` fires 1000 GOs on a chosen device with a silent file, and prints the percentiles of: asked to director, asked to first frame rendered, and with the delay that the device reports.
- [ ] (shared output done; a direct one is pending) Measure on this computer (Linux) and record it. Windows, macOS and the loop-back recording need other hardware: list them as pending, not as done.
- [x] Whole suite, review, pull request, CI green, merge.

## Rulings during the work

- **Three preparers, not one; cues other than the standby use two at most.** Files that hang must not hold the standby cue. Cost if wrong: one more idle thread.
- **Devices are looked for, opened and closed on threads of their own.** Some systems take long, and a GO must not wait. `send_elsewhere` receives the channels of the new device for the same reason. Cost: a short time at the start in which the device is neither lost nor open.
- **A device without the wanted rate opens at the nearest one**, and what sounds is prepared again for it (E7). The plan did not say it. Cost: a short gap in a sound when a device returns with another rate.
- **New configuration:** `output.retry_ms` (1000), and `output.stall_ms` (1000, 0 turns it off) for a device that stops asking for sound without an error. Cost: a device that pauses by itself for longer is opened again.
- **A cue that sounds keeps its clip** if it is whole, outside E1: it shares the memory, and can be repeated at once.
- **With no device at all the show runs in silence** on a virtual one, instead of leaving every cue loading.

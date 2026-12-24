# Fauste Live Model Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The repository with its checks, and `fl-model`: the show and every rule of spec §4 as pure functions, tested rule by rule.

**Architecture:** `Live` holds the show, the standby cue, the voices as the model knows them, and undo. It takes commands and engine events with the current time, and returns actions for the engine. It does no I/O, starts no thread and never reads the clock.

**Tech Stack:** Rust 1.98.1 (edition 2024), serde, proptest.

**Spec:** `docs/superpowers/specs/2026-12-24-fauste-live-design.md` (§1.2, §3.1, §4, §12)

## Global Constraints

- English everywhere; no third-party product names (Fauste Core spec §3), checked from the first commit.
- `unsafe_code` forbidden; `unwrap`, `expect`, `panic` denied outside tests; `clippy::indexing_slicing` denied in `fl-model`.
- Every tunable value is a `Config` field with a default and a range.
- One test per rule, named after it (`r4_…`).
- Licence `GPL-3.0-or-later` with `NOTICE`.

## Review Focus

- GO pressed again and again on a cue that is still loading, then the file arrives: one cue sounds, not two. (Task 4)
- A cue that finishes loading after the operator chose another one, or after Escape: it never sounds. (Task 4)
- A fade up fired while everything is being stopped: the stopped sound does not come back. (Task 5)
- Undo that would remove or replace the file of a sounding cue: refused, and the sound goes on. (Task 6)
- A show with damaged numbers (a level that is not a number, a target that no longer exists): no panic. (Tasks 2 and 5)

---

### Task 1: The repository

**Files:** the initial commit on `master` (spec, plan, `LICENSE`, `NOTICE`, `README.md`, `.gitignore`, hooks and names check). Then, on a branch: `Cargo.toml`, `rust-toolchain.toml`, `clippy.toml`, `deny.toml`, `.github/**`, `.claude/**`, `CLAUDE.md`, `AGENTS.md`, `CONTRIBUTING.md`, `SECURITY.md`, `docs/technical/README.md`.

- [ ] Copy the names check, its tests and the hooks from Fauste Core; turn the hooks on before the first commit.
- [ ] README in the family's order, saying that the application is in development and cannot be used yet. The icon, screenshot, install and website sections arrive with what they describe.
- [ ] CI: `test (<os>)`, `deny`, `android` (clippy of `fl-model`), and `title`, `commits`, `names`. release-please arrives with the first version that can be run: a release with no application would mislead.
- [ ] `clippy`, `test`, `deny` pass.

### Task 2: The show

**Files:** `crates/fl-model/src/{lib,level,show,config}.rs`; tests in `crates/fl-model/tests/it/`.

**Interfaces — produces:**
- `CueId(u64)`, `OutputId(u64)`, `VoiceId(u64)`.
- `Level`: decibels in −100..=12, `Level::OFF` = −100; `Level::new(f32)` clamps and turns a value that is not a number into `OFF`; `gain(self) -> f32` (0 for `OFF`). It deserializes through `new`.
- `Show { name, outputs: Vec<Output>, cues: Vec<Arc<Cue>> }`; `Show::new(name)` has one stereo output `Main`; `cue(id)`, `position(id)`, `next_after(id)`.
- `Output { id, name, layout: Layout }`, `Layout::{Mono, Stereo}`, `Layout::matrix() -> &'static [[f32; 2]]` (one row per output channel).
- `Cue { id, number, name, notes, colour: Option<Colour>, kind }`; `CueKind::{Audio(AudioCue), Fade(FadeCue), Stop(StopCue)}`.
- `AudioCue { file: PathBuf, level: Level, sends: Vec<Send> }`, `Send { output, level }`; an output with no send is off.
- `FadeCue { target, level, duration_ms: u32, curve: Curve, stop_target: bool }`, `Curve::{Linear, EqualPower}`; `StopCue { target: StopTarget, fade_ms: u32 }`, `StopTarget::{Cue(CueId), All}`.
- `Config { go: { min_interval_ms: 300 (0–2000) }, stop: { fade_ms: 2000 (0–60000) }, engine: { max_voices: 64 (1–1024), declick_ms: 5 (1–50) }, edit: { undo_levels: 200 (1–10000) } }`; `Config::clamp(&mut self) -> Vec<&'static str>` returns the fields it corrected.

- [ ] Tests: `r1_the_order_is_the_list_and_numbers_may_repeat`, `r2_a_new_audio_cue_goes_to_the_first_output_only`, `r17_a_new_show_has_one_stereo_output_called_main`, `r20_a_mono_output_sums_at_minus_six_decibels` (each side `0.5`), `a_level_that_is_not_a_number_is_silence`, `a_show_survives_a_round_trip_through_json`, `config_values_out_of_range_are_corrected_and_named`.
- [ ] Red, implement, green, commit.

### Task 3: GO and standby

**Files:** `crates/fl-model/src/live.rs`, `tests/it/go.rs`

**Interfaces — produces:**
- `Live::new(show: Show, standby: Option<CueId>) -> Live`: an unknown or missing standby becomes the first cue. It returns no action, so nothing sounds (R14).
- `Live::apply(&mut self, command: Command, now: Duration, config: &Config) -> Vec<Action>`
- `Live::on_event(&mut self, event: Event, now: Duration, config: &Config) -> Vec<Action>`
- `Command::{Go { repeat: bool }, Standby(CueId), StandbyNext, StandbyPrevious, FadeStopAll, Panic, Edit(Edit), Undo, Redo}`
- `Event::{MediaReady(CueId), MediaLoading(CueId), MediaBroken(CueId), VoiceEnded(VoiceId)}`
- `Action::{Start { voice, cue, level, sends }, Fade { voice, to, duration_ms, curve, stop }, Stop { voice, fade_ms }, SetLevels { voice, level, sends }, SilenceAll, Notice(Notice)}`
- `Notice::{EndOfList, TooSoon, Broken(CueId), Loading(CueId), NothingSounding(CueId), TooManyVoices(CueId), CueSounding(CueId), LastOutput}`
- `Media::{Loading, Ready, Broken}`; `media(cue) -> Media`; a cue the engine has said nothing about is `Loading`; fade and stop cues are always `Ready`.

- [ ] Tests: `r4_go_fires_the_standby_and_moves_on`, `r4_after_the_last_cue_go_only_says_so`, `r5_a_second_go_too_soon_is_ignored`, `r5_zero_turns_the_protection_off`, `r5_a_held_key_counts_once`, `r6_choosing_the_standby_changes_no_sound`, `r9_a_sounding_cue_starts_again`, `r9_too_many_voices_keep_the_cue_on_standby`, `r14_opening_a_show_sounds_nothing`.
- [ ] Red, implement, green, commit.

### Task 4: Broken and loading cues

- [ ] Tests: `r7_a_broken_cue_stays_on_standby_however_many_gos`, `r7_the_arrow_skips_it`, `r8_a_loading_cue_sounds_when_it_is_ready`, `r8_gos_while_it_loads_never_fire_the_next_cue`, `r8_a_go_right_after_it_sounds_is_too_soon` (the interval of R5 counts from the moment it sounds), `r8_a_cue_that_turns_out_broken_stays`, `r8_another_standby_abandons_it`, `r11_fade_stop_all_abandons_it`, `r12_panic_abandons_it`.
- [ ] Red, implement, green, commit.

### Task 5: Fades and stops

A voice that is being stopped never comes back: fades do not reach it, and a new stop only applies if it ends sooner.

- [ ] Tests: `r10_a_fade_reaches_the_sounding_voice`, `r10_with_nothing_sounding_it_says_so_and_moves_on`, `r10_a_fade_replaces_a_fade`, `r10_a_fade_does_not_bring_back_a_stopping_voice`, `r2_a_stop_cue_stops_its_target`, `r2_a_stop_cue_stops_everything`, `a_slower_stop_does_not_lengthen_a_stop`, `r11_fade_stop_all_uses_the_configured_time`, `r11_twice_is_a_panic`, `r11_twice_after_the_end_is_not_a_panic`, `r12_panic_silences_and_forgets_every_voice`, `r13_neither_moves_the_standby`, `a_fade_whose_target_was_deleted_says_so`.
- [ ] Red, implement, green, commit.

### Task 6: Editing and undo

**Files:** `crates/fl-model/src/edit.rs`, `tests/it/editing.rs`

**Interfaces — produces:** `Edit::{Rename(String), AddCue { index, cue: NewCue }, RemoveCue(CueId), MoveCue { cue, to }, UpdateCue(Cue), AddOutput { name, layout }, UpdateOutput(Output), RemoveOutput(OutputId)}`; `NewCue` is a `Cue` without id. `Show` keeps `next_id`, so that an id is never used twice.

An edit, an undo and a redo go through one door: build the new show, refuse it if a sounding cue would disappear or change its file, then send `SetLevels` for the voices whose levels changed.

- [ ] Tests: `r15_a_sounding_cue_cannot_be_deleted`, `r15_nor_change_its_file`, `r15_nor_by_undo`, `r15_its_levels_change_at_once`, `r16_undo_and_redo_restore_the_show`, `r16_undo_does_not_touch_the_standby_or_the_sound`, `r16_undo_has_a_limit`, `r16_a_new_edit_forgets_redo`, `r17_the_last_output_cannot_be_removed`, `removing_an_output_removes_its_sends_and_undo_restores_them`, `deleting_the_standby_moves_it_to_the_next_cue`, `the_first_cue_of_an_empty_show_goes_on_standby`, `a_changed_file_is_loading_again`.
- [ ] Red, implement, green, commit.

### Task 7: The patch

**Files:** `crates/fl-model/src/patch.rs`, `tests/it/patch.rs`

**Interfaces — produces:** `DeviceRef { backend: String, device: String }`; `Route { device: DeviceRef, channels: Vec<u16> }`; `Patch(BTreeMap<OutputId, Route>)`; `Patch::route(&self, output) -> Option<&Route>` (`None`: the default device, marked as not assigned); `Patch::affected(&self, lost: &DeviceRef) -> Vec<OutputId>`; `Patch::send_elsewhere(&mut self, lost: &DeviceRef, to: &DeviceRef, channels: u16)`: the outputs of the lost device move to the same channels of `to`, or to its first ones when it has fewer.

- [ ] Tests: `r18_the_patch_is_not_in_the_show`, `r19_an_output_with_no_patch_has_no_route`, `r20_outputs_may_share_channels`, `r25_send_elsewhere_moves_only_the_lost_outputs`, `r25_channels_the_new_device_lacks_fall_back_to_its_first`.
- [ ] Red, implement, green, commit.

### Task 8: Invariants and documents

- [ ] Property test `random_shows_keep_the_invariants`, over random commands and events: a voice starts only in answer to a GO or to the loading of the cue a GO asked for; one GO starts at most one voice; after a panic no voice is left; the standby and every voice point to a cue of the show; voices never exceed `max_voices`.
- [ ] `docs/technical/model.md`; `CLAUDE.md` table of crates.
- [ ] Whole suite, review of the branch, pull request, CI green, merge.

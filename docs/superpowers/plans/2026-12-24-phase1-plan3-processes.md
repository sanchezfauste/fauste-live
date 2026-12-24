# Fauste Live Store, Link and Processes Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** the engine runs in a process of its own, keeps the show on disk, and goes on whatever happens to the interface.

**Architecture:** `fl-store` reads and writes files, with a thread that saves. `fl-link` carries JSON messages over a local socket or named pipe. In `fl-app`, the engine process has a `Host` thread that joins the engine, the saver and the link, and never does slow work itself. A text interface, `fauste-live console`, stands in for the window until plan 4 and stays for tests.

**Tech Stack:** interprocess (0BSD or Apache-2.0), directories, getrandom, tracing-subscriber, tracing-appender.

**Spec:** `docs/superpowers/specs/2026-12-24-fauste-live-design.md` (§3.2, §4.4, §6, §9)

## Global Constraints

- The engine never waits for the interface (P7), nor for a disk.
- No network port (P8). A message has a maximum size. Everything that arrives is checked before use.
- Files are untrusted: a damaged one never crashes, and is never overwritten without a copy.
- Every tunable value is a `Config` field.

## Review Focus

- The interface is killed during a cue: the sound does not change, and a new interface shows the show as it is. (Task 4)
- The interface freezes with its socket full: the engine goes on, and a new interface is accepted. (Tasks 3, 4)
- The engine is killed: the next one opens the same show with the same standby and plays nothing. (Task 4)
- A file name that is not valid Unicode: the show can still be saved and opened. (Task 1)
- Two programs started at once: one engine only. (Task 4)

---

### Task 1: Files

**Files:** `crates/fl-store/src/{lib,paths,atomic,show_file,config,patches,session}.rs`, `crates/fl-model/src/show.rs`

**Interfaces — produces:**
- `Paths::{system() -> Option<Paths>, under(&Path)}`; `FAUSTE_LIVE_HOME` moves everything (S6).
- `ShowDoc { id: String, show: Show }`; `load_show(path, backups) -> Result<Opened, OpenError>`, `Opened { doc, warnings, backup: Option<usize> }`, `OpenError::{Missing, TooNew(u64), Damaged(String), Io(String)}`; `save_show(path, &doc, backups) -> io::Result<()>`.
- `load_config`, `load_patch(id)`, `save_patch`, `load_session`, `save_session`; `Session { show: Option<PathBuf>, standby: Option<CueId> }`.
- In `fl-model`: `Show::check() -> Result<(), String>` (an output at least, no repeated ids); a file name that is not Unicode is written as its raw units; `Config.store { save_debounce_ms: 1000 (0–60000), backups: 10 (0–100) }`, `Config.interface { max_restarts: 3 (0–100), restart_window_secs: 60 (1–3600), unresponsive_ms: 3000 (500–60000) }`.

- [x] Tests: `s1_a_newer_version_is_refused`, `s2_paths_under_the_folder_travel_with_it`, `s2_other_paths_are_absolute`, `s3_the_last_versions_are_kept`, `s5_a_damaged_file_opens_the_newest_good_backup`, `s5_a_damaged_value_takes_its_default`, `a_damaged_file_is_kept_aside_before_it_is_replaced`, `a_name_that_is_not_unicode_survives`, `a_show_with_repeated_ids_is_damaged`, `s6_the_home_moves_everything`, `a_show_id_never_leaves_its_folder`.

### Task 2: The saver

**Interfaces — produces:** `Saver::spawn(paths, &Config)`; `show(path, ShowDoc)`, `patch(id, Patch)`, `session(Session)` return at once and only the last of each is written; `events() -> Vec<SaveEvent>`, `SaveEvent::{Saved(PathBuf), Failed { path, error, copy: Option<PathBuf> }}`; `finish()` writes what is pending.

- [x] Tests: `many_edits_are_one_write`, `finish_writes_what_is_pending`, `s4_a_file_that_cannot_be_written_leaves_a_copy_and_is_tried_again`.

### Task 3: The link

**Files:** `crates/fl-link/src/{lib,message,frame,server,client}.rs`

**Interfaces — produces:**
- `ToEngine::{Hello { version, token }, Pong(u64), Command { command, age_us }, Select, SetPatch, SendElsewhere, NewShow { name }, Open(PathBuf), SaveAs(PathBuf), Devices, Close { stop: bool }}`
- `ToInterface::{Welcome, Refused(Refusal), Show(ShowView), State(State), Notice(LinkNotice), Devices(Vec<Device>), Raise, Ping(u64), ConfirmClose, Bye(Bye)}`
- `Server::start(endpoint_dir, …) -> Server`, `events() -> &Receiver<ServerEvent>`, `send(ToInterface)` never blocks; `Client::connect(dir) -> Result<Client, ConnectError>`, `send`, `poll() -> Vec<ToInterface>`, which answers the pings, `is_connected()`.
- A frame is a length of 4 bytes and JSON, `MAX_FRAME` 64 MiB. The endpoint and a random token are in a file that only the user can read.

A slow interface receives the last `Show` and the last `State`, and up to 256 notices.

- [x] Tests: `a_message_goes_and_comes_back`, `p8_another_version_is_refused`, `p8_a_wrong_token_is_refused`, `a_frame_that_is_too_long_ends_the_connection`, `garbage_ends_the_connection_and_the_server_goes_on`, `p7_a_frozen_interface_does_not_hold_the_engine`, `p7_only_the_last_state_is_kept`, `p4_a_live_interface_is_raised_and_the_second_refused`, `p4_a_frozen_interface_is_replaced_and_its_commands_ignored`.

### Task 4: The processes

**Files:** `crates/fl-app/src/{lib,main,host,launch,logging,console}.rs`, `tests/processes.rs`

`fauste-live engine` holds a lock file while it runs; a second engine leaves. `fauste-live console` connects, starting an engine if there is none (P1), prints what changes, and reads commands: `go`, `next`, `previous`, `stop`, `panic`, `add <file>`, `undo`, `redo`, `open <file>`, `save <file>`, `close`, `close!`. `--restarted`, for the one that the engine starts, only shows.

- [x] Tests, with real processes and a device with no sound card (`FAUSTE_LIVE_BACKEND=null`): `p1_the_engine_starts_by_itself_and_only_once`, `p2_a_second_interface_sees_the_same_show`, `p3_a_killed_interface_is_started_again_and_the_sound_goes_on`, `p3_an_interface_that_keeps_falling_is_not_started_for_ever`, `p5_closing_while_it_sounds_asks`, `p5_closing_saves`, `p6_after_the_engine_dies_the_show_is_as_it_was_and_silent`.

### Task 5: Documentation, review, pull request

- [x] `docs/technical/{store,processes}.md`, README, `CLAUDE.md`, CI (Android: `fl-store`).
- [x] Whole suite, review, CI green, merge.

## Rulings during the work

- **A show that had ended comes back ended** (`Live::resume`). Opening it with the first cue on standby, as the plan implied, would start the show again if the operator insists on GO after a failure in the last cue. Cost if wrong: after such a failure the operator chooses the cue by hand.
- **The interface is pinged only when another one arrives**, not all the time. Nothing else needs to know that it is frozen.
- **If the director falls, the engine process ends** and P6 applies, instead of a second way to recover inside the process that no test could reach.
- **Writing files atomically is written again here**, simpler than in Fauste Player. It can move to Fauste Core when the player uses it (rule 12). Cost: two versions meanwhile.
- **Drafts are not deleted** when a show is given a place. Cost: small files that stay in the data folder.
- **An interface that had an engine starts another only if `engine.json` is still there.** Closing removes that file and dying cannot. Killing the interface on its way, the first solution, lost sight of it when another one connected first. Cost if wrong: after a failure the operator opens the application by hand.

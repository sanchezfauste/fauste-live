//! A long show on a real device, with silent files (spec §10). It fires cues as
//! an operator does, for as long as it is told, and says at the end whether
//! something would have been heard.
//!
//! `cargo run --release -p fl-engine --example soak -- [options]`
//!
//! - `--minutes <n>`: how long (120, what each release needs).
//! - `--list`, `--backend <id>`, `--device <id>` and `--buffer <frames>`, as in
//!   `go_latency`.
#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::process::ExitCode;
use std::time::{Duration, Instant};

use common::{number, ready, report, wait};
use fl_model::{AudioCue, Command, Config, CueKind, NewCue, Show, StopCue, StopTarget, Then};

/// The memory of this process in MiB, where the system tells it.
fn memory() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|line| line.starts_with("VmRSS:"))?;
    let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kib / 1024)
}

fn main() -> ExitCode {
    if common::listed() {
        return ExitCode::SUCCESS;
    }
    let length = Duration::from_mins(number("--minutes", 120).into());
    let mut config = Config::default();
    config.output.buffer_frames = number("--buffer", config.output.buffer_frames);
    let dir = tempfile::tempdir().expect("a temporary directory");
    let mut show = Show::new("Soak");
    // Effects, music kept whole and music that is read while it sounds.
    for secs in [1, 8, 25, 90, 240] {
        let path = dir.path().join(format!("{secs}.wav"));
        common::silence(&path, &config, secs);
        for _ in 0..3 {
            let audio = AudioCue::new(path.clone(), &show);
            let mut cue = NewCue::new("", CueKind::Audio(audio));
            if secs == 8 {
                cue.then = Then::Continue { after_ms: 1500 };
            }
            show.push(cue);
        }
    }
    let stop = StopCue {
        target: StopTarget::All,
        fade_ms: 3000,
    };
    show.push(NewCue::new("", CueKind::Stop(stop)));
    let first = show.cues[0].id;
    let engine = common::engine(show, config);

    let start = Instant::now();
    let (mut minute, mut early) = (0, None);
    let mut times = Vec::new();
    let mut pace = 0_u64;
    while start.elapsed() < length {
        if engine.view().state.standby.is_none() {
            engine.command(Command::Standby(first));
        }
        wait("a cue is not ready", || ready(&engine));
        let before = engine.view().state.last_go;
        engine.command(Command::Go { repeat: false });
        // From one to seven seconds, at another moment of the block each time.
        pace = (pace * 31 + 17) % 6007;
        std::thread::sleep(Duration::from_millis(1000 + pace));
        let go = engine.view().state.last_go;
        if go.map(|go| go.voice) != before.map(|go| go.voice) {
            times.extend(go.map(|go| go.to_render));
        }
        let minutes = start.elapsed().as_secs() / 60;
        if minutes > minute {
            minute = minutes;
            let state = engine.view().state;
            let now = memory();
            // The first minutes fill the memory with files.
            if early.is_none() && start.elapsed() > (length / 10).max(Duration::from_mins(1)) {
                early = now;
            }
            println!(
                "{minute} min: {} GOs, {} sounding, xruns {}, blocks without file {}, {} MiB",
                times.len(),
                state.voices.len(),
                state.xruns,
                state.starved,
                now.unwrap_or(0)
            );
        }
    }
    report("key to first block", times.into_iter());
    let state = engine.view().state;
    let lost = state.outputs.iter().any(|output| output.lost);
    let grown = early
        .zip(memory())
        .is_some_and(|(early, end)| end > early + 50);
    let good = state.xruns == 0 && state.starved == 0 && !lost && !grown;
    println!(
        "xruns {}, blocks without file {}, device lost {lost}, memory grows {grown}: {}",
        state.xruns,
        state.starved,
        if good { "GOOD" } else { "NOT GOOD" }
    );
    if good {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

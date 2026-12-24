//! Measures the time of GO on a real device, with a silent file (spec §8).
//!
//! `cargo run --release -p fl-engine --example go_latency -- [options]`
//!
//! - `--list`: the devices.
//! - `--backend <id>` and `--device <id>`: default, those of the system.
//! - `--count <n>`: how many GOs (1000).
//! - `--buffer <frames>` (256).
//! - `--voices <n>`: long files that sound meanwhile (0).
#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::time::Duration;

use common::{number, ready, report, wait};
use fl_engine::director::GoTiming;
use fl_model::{AudioCue, Command, Config, CueKind, NewCue, Show};

fn main() {
    if common::listed() {
        return;
    }
    let count = number("--count", 1000) as usize;
    let voices = number("--voices", 0);
    let mut config = Config::default();
    config.go.min_interval_ms = 0;
    config.output.buffer_frames = number("--buffer", config.output.buffer_frames);
    config.engine.max_voices = voices + 8;
    let dir = tempfile::tempdir().expect("a temporary directory");
    let (file, long) = (dir.path().join("silence.wav"), dir.path().join("long.wav"));
    common::silence(&file, &config, 1);
    // Three minutes are more than what is kept whole in memory.
    common::silence(&long, &config, 180);

    let mut show = Show::new("Latency");
    for _ in 0..voices {
        let audio = AudioCue::new(long.clone(), &show);
        show.push(NewCue::new("", CueKind::Audio(audio)));
    }
    let cue = show.push(NewCue::new("", CueKind::Audio(AudioCue::new(file, &show))));
    let engine = common::engine(show, config);
    let last = || engine.view().state.last_go;

    for n in 0..voices as usize {
        wait("a long file is not ready", || ready(&engine));
        engine.command(Command::Go { repeat: false });
        wait("a long file does not sound", || {
            engine.view().state.voices.len() > n
        });
    }
    let mut all: Vec<GoTiming> = Vec::with_capacity(count);
    for index in 0..count {
        engine.command(Command::Standby(cue));
        wait("the cue is not ready", || ready(&engine));
        let before = last().map(|go| go.voice);
        engine.command(Command::Go { repeat: false });
        wait("a GO was not rendered", || {
            last().map(|go| go.voice) != before
        });
        all.extend(last());
        // At another moment of the block each time.
        std::thread::sleep(Duration::from_micros(
            20_000 + (index as u64 * 1370) % 11_000,
        ));
    }
    report("key to director", all.iter().map(|go| go.to_director));
    report("key to first block", all.iter().map(|go| go.to_render));
    match all.iter().map(|go| go.device).collect::<Option<Vec<_>>>() {
        Some(device) => {
            report("added by the device", device.iter().copied());
            let whole = all.iter().zip(&device).map(|(go, d)| go.to_render + *d);
            report("key to sound", whole);
        }
        None => println!("the device does not tell its latency"),
    }
    let state = engine.view().state;
    println!(
        "sounding {}, xruns {}, blocks without file {}",
        state.voices.len(),
        state.xruns,
        state.starved
    );
}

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

use std::time::{Duration, Instant};

use fc_backends::system_backends;
use fl_engine::director::{Director, GoTiming, Setup};
use fl_engine::engine::Engine;
use fl_engine::reader::Readers;
use fl_model::{AudioCue, Command, Config, CueKind, DeviceRef, Live, Media, NewCue, Patch, Show};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let option = |name: &str| {
        let at = args.iter().position(|arg| arg == name)?;
        args.get(at + 1).cloned()
    };
    let backends = system_backends();
    if args.iter().any(|arg| arg == "--list") {
        for backend in &backends {
            for device in backend.enumerate_devices().unwrap_or_default() {
                println!("{}\t{}\t{}", backend.id().0, device.id.0, device.name);
            }
        }
        return;
    }
    let count: usize = option("--count").map_or(1000, |n| n.parse().expect("a number"));
    let mut config = Config::default();
    config.go.min_interval_ms = 0;
    if let Some(frames) = option("--buffer") {
        config.output.buffer_frames = frames.parse().expect("a number");
    }
    let wanted = option("--backend");
    let device = backends
        .iter()
        .filter(|b| wanted.as_ref().is_none_or(|id| b.id().0 == *id))
        .find_map(|b| {
            let device = option("--device").or_else(|| b.default_device().map(|d| d.0))?;
            Some(DeviceRef {
                backend: b.id().0,
                device,
            })
        })
        .expect("an audio device");
    println!("device: {} / {}", device.backend, device.device);
    println!("buffer: {} frames asked", config.output.buffer_frames);

    let dir = tempfile::tempdir().expect("a temporary directory");
    let file = dir.path().join("silence.wav");
    let long = dir.path().join("long.wav");
    let voices: u32 = option("--voices").map_or(0, |n| n.parse().expect("a number"));
    config.engine.max_voices = voices + 8;
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: config.output.sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    // Three minutes are more than what is kept whole in memory.
    for (path, secs) in [(&file, 1), (&long, 180)] {
        let mut writer = hound::WavWriter::create(path, spec).expect("a file");
        for _ in 0..config.output.sample_rate * 2 * secs {
            writer.write_sample(0_i16).expect("written");
        }
        writer.finalize().expect("written");
    }

    let mut show = Show::new("Latency");
    for _ in 0..voices {
        let audio = AudioCue::new(long.clone(), &show);
        show.push(NewCue::new("", CueKind::Audio(audio)));
    }
    let cue = show.push(NewCue::new("", CueKind::Audio(AudioCue::new(file, &show))));
    let setup = Setup {
        live: Live::new(show, None),
        patch: Patch::default(),
        readers: Readers::spawn().expect("threads"),
        config,
        backends,
        default_device: Some(device),
        threads: true,
    };
    let engine = Engine::spawn(Director::new(setup, Instant::now())).expect("a thread");
    let wait = |what: &str, done: &dyn Fn() -> bool| {
        let limit = Instant::now() + Duration::from_secs(10);
        while !done() {
            assert!(Instant::now() < limit, "{what}");
            std::thread::sleep(Duration::from_millis(1));
        }
    };
    let last = || engine.view().state.last_go;
    let ready = || {
        let state = engine.view().state;
        let mut media = state.media.iter();
        media.any(|(cue, media)| Some(*cue) == state.standby && *media == Media::Ready)
    };
    wait("the cue is not ready", &ready);
    std::thread::sleep(Duration::from_millis(1500));
    let lost = engine.view().state.outputs.iter().any(|o| o.lost);
    assert!(!lost, "the device does not open");

    for n in 0..voices as usize {
        wait("a long file is not ready", &ready);
        engine.command(Command::Go { repeat: false });
        wait("a long file does not sound", &|| {
            engine.view().state.voices.len() > n
        });
    }
    let mut all: Vec<GoTiming> = Vec::with_capacity(count);
    for index in 0..count {
        engine.command(Command::Standby(cue));
        wait("the cue is not ready", &ready);
        let before = last().map(|go| go.voice);
        engine.command(Command::Go { repeat: false });
        wait("a GO was not rendered", &|| {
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

fn report(name: &str, times: impl Iterator<Item = Duration>) {
    let mut ms: Vec<f64> = times.map(|t| t.as_secs_f64() * 1000.0).collect();
    ms.sort_by(f64::total_cmp);
    let at = |part: f64| {
        ms.get(((ms.len() - 1) as f64 * part) as usize)
            .copied()
            .unwrap_or(0.0)
    };
    println!(
        "{name:<20} p50 {:6.2}  p95 {:6.2}  p99 {:6.2}  max {:6.2} ms",
        at(0.5),
        at(0.95),
        at(0.99),
        at(1.0)
    );
}

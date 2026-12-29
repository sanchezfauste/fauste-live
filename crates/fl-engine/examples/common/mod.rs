//! What the measurements on a real device share. Everything that they play is
//! silent.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use fc_backends::{AudioBackend, system_backends};
use fl_engine::director::{Director, Setup};
use fl_engine::engine::Engine;
use fl_engine::reader::Readers;
use fl_model::{Config, DeviceRef, Live, Media, Patch, Show, Wall};

/// The value of an option of the command line.
pub fn option(name: &str) -> Option<String> {
    let mut args = std::env::args().skip_while(|arg| arg != name);
    args.nth(1)
}

pub fn number(name: &str, default: u32) -> u32 {
    option(name).map_or(default, |n| n.parse().expect("a number"))
}

/// With `--list`, writes the devices, and there is nothing else to do.
pub fn listed() -> bool {
    let asked = std::env::args().any(|arg| arg == "--list");
    if asked {
        for backend in &system_backends() {
            for device in backend.enumerate_devices().unwrap_or_default() {
                println!("{}\t{}\t{}", backend.id().0, device.id.0, device.name);
            }
        }
    }
    asked
}

fn device(backends: &[Arc<dyn AudioBackend>]) -> DeviceRef {
    let wanted = option("--backend");
    backends
        .iter()
        .filter(|b| wanted.as_ref().is_none_or(|id| b.id().0 == *id))
        .find_map(|b| {
            let device = option("--device").or_else(|| b.default_device().map(|d| d.0))?;
            Some(DeviceRef {
                backend: b.id().0,
                device,
            })
        })
        .expect("an audio device")
}

/// A stereo file with no sound.
pub fn silence(path: &Path, config: &Config, secs: u32) {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: config.output.sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(path, spec).expect("a file");
    for _ in 0..config.output.sample_rate * 2 * secs {
        writer.write_sample(0_i16).expect("written");
    }
    writer.finalize().expect("written");
}

/// The engine on the device that was asked for, when its first cue is ready.
pub fn engine(show: Show, config: Config) -> Engine {
    let backends = system_backends();
    let device = device(&backends);
    println!("device: {} / {}", device.backend, device.device);
    println!("buffer: {} frames asked", config.output.buffer_frames);
    let setup = Setup {
        live: Live::new(show, None),
        patch: Patch::default(),
        readers: Readers::spawn().expect("threads"),
        clock: Box::new(|| Wall { day: 0, ms: 0 }),
        messages: None,
        config,
        backends,
        default_device: Some(device),
        threads: true,
    };
    let engine = Engine::spawn(Director::new(setup, Instant::now())).expect("a thread");
    wait("the first cue is not ready", || ready(&engine));
    std::thread::sleep(Duration::from_millis(1500));
    let lost = engine.view().state.outputs.iter().any(|o| o.lost);
    assert!(!lost, "the device does not open");
    engine
}

pub fn ready(engine: &Engine) -> bool {
    let state = engine.view().state;
    let mut media = state.media.iter();
    media.any(|(cue, media)| Some(*cue) == state.standby && *media == Media::Ready)
}

pub fn wait(what: &str, done: impl Fn() -> bool) {
    let limit = Instant::now() + Duration::from_secs(10);
    while !done() {
        assert!(Instant::now() < limit, "{what}");
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Writes how long something takes, and gives its 99th percentile.
pub fn report(name: &str, times: impl Iterator<Item = Duration>) -> f64 {
    let mut ms: Vec<f64> = times.map(|t| t.as_secs_f64() * 1000.0).collect();
    ms.sort_by(f64::total_cmp);
    let at = |part: f64| {
        let index = (ms.len().saturating_sub(1) as f64 * part) as usize;
        ms.get(index).copied().unwrap_or(0.0)
    };
    println!(
        "{name:<20} p50 {:6.2}  p95 {:6.2}  p99 {:6.2}  max {:6.2} ms",
        at(0.5),
        at(0.95),
        at(0.99),
        at(1.0)
    );
    at(0.99)
}

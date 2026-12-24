//! One device: its mixer, its stream, and the virtual clock that keeps the
//! show going while the device is lost (R22).

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Sender, unbounded};

use fc_backends::{
    AudioBackend, BackendError, DeviceId, OutputStream, Pacer, Renderer, StreamConfig,
    StreamErrorKind, StreamErrorSink,
};
use fl_model::{Config, DeviceRef};

use crate::mixer::{Mix, Mixer, MixerHandle};

/// The mixer of a bus without its device never has fewer channels.
const LEAST_CHANNELS: u16 = 2;

/// A device just opened.
struct Open {
    stream: Box<dyn OutputStream>,
    name: String,
    channels: u16,
}

type Opened = Result<Open, BackendError>;
/// With the generation it was opened for.
type Answer = (u64, Opened);

/// What happened to a device since the last look.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Change {
    /// To be told to the operator: it was lost, or it came back.
    pub lost: Option<bool>,
    /// It was opened: its channels may be others.
    pub opened: bool,
    /// It runs without real-time priority. Told once.
    pub refused: bool,
    /// Its rate is another one: what was prepared for it no longer serves.
    pub rate: bool,
}

pub(crate) struct Bus {
    pub device: DeviceRef,
    /// What people call the device; its id until it is found.
    pub name: String,
    pub rate: u32,
    /// The channels of the device, once known.
    pub channels: u16,
    backend: Option<Arc<dyn AudioBackend>>,
    mixer: Arc<Mutex<Mixer>>,
    handle: MixerHandle,
    stream: Option<Box<dyn OutputStream>>,
    link: Arc<Link>,
    opening: bool,
    /// The operator was told that it is lost.
    told_lost: bool,
    told_refused: bool,
    /// It was never opened, nor failed to: nobody has been told anything.
    first: bool,
    opened: (Sender<Answer>, Receiver<Answer>),
    retry_at: Instant,
    clock: Option<Pacer>,
    blocks_at_loss: u64,
    seen: (u64, Instant),
    scratch: Vec<f32>,
    threads: bool,
}

/// What the callback shares with the bus.
#[derive(Default)]
struct Link {
    /// Only the renderer of this generation sounds: one left behind by a
    /// lost device must not move the show on.
    generation: AtomicU64,
    blocks: AtomicU64,
    lost: AtomicBool,
    xruns: AtomicU64,
    /// The system refused real-time priority.
    refused: AtomicBool,
}

struct BusRenderer {
    mixer: Arc<Mutex<Mixer>>,
    link: Arc<Link>,
    generation: u64,
}

impl Renderer for BusRenderer {
    fn render(&mut self, out: &mut [f32], channels: usize) {
        if self.link.generation.load(Ordering::Acquire) == self.generation
            && let Ok(mut mixer) = self.mixer.try_lock()
        {
            self.link.blocks.fetch_add(1, Ordering::AcqRel);
            mixer.render(out, channels);
        } else {
            out.fill(0.0);
        }
    }
}

struct Errors {
    link: Arc<Link>,
    generation: u64,
}

impl StreamErrorSink for Errors {
    fn report(&self, kind: StreamErrorKind) {
        match kind {
            StreamErrorKind::DeviceLost => {
                if self.link.generation.load(Ordering::Acquire) == self.generation {
                    self.link.lost.store(true, Ordering::Release);
                }
            }
            StreamErrorKind::Xrun => {
                self.link.xruns.fetch_add(1, Ordering::Relaxed);
            }
            StreamErrorKind::RealtimeDenied => {
                self.link.refused.store(true, Ordering::Release);
            }
            StreamErrorKind::Other => {}
        }
    }
}

impl Bus {
    /// `threads`: opens and closes the device away from the caller, who may
    /// have a GO to attend to.
    pub fn new(
        device: DeviceRef,
        backends: &[Arc<dyn AudioBackend>],
        config: &Config,
        epoch: Instant,
        now: Instant,
        threads: bool,
    ) -> Self {
        let backend = backends
            .iter()
            .find(|b| b.id().0 == device.backend)
            .cloned();
        let rate = config.output.sample_rate;
        // Voices that end in a de-click take a place besides those that sound.
        // And the headphones never take the place of the show (R60).
        let voices = config.engine.max_voices as usize * 2 + 2;
        // Its channels are not known yet. Only the meters have this limit.
        let meters = 64;
        let declick = frames(config.engine.declick_ms, rate);
        let (mixer, handle) = Mixer::new(meters, voices, declick, epoch);
        let mut bus = Self {
            name: device.device.clone(),
            device,
            rate,
            channels: LEAST_CHANNELS,
            backend,
            mixer: Arc::new(Mutex::new(mixer)),
            handle,
            stream: None,
            link: Arc::new(Link::default()),
            opening: false,
            told_lost: false,
            told_refused: false,
            first: true,
            opened: unbounded(),
            retry_at: now,
            clock: None,
            blocks_at_loss: 0,
            seen: (0, now),
            scratch: Vec::new(),
            threads,
        };
        bus.start_clock(config, now);
        bus.open(config, now);
        bus
    }

    pub fn send(&mut self, mix: Mix) {
        if self.handle.send(mix).is_err() {
            tracing::error!(device = self.name, "the mixer takes no more commands");
        }
    }

    /// The show runs on the virtual clock.
    pub fn is_away(&self) -> bool {
        self.stream.is_none()
    }

    /// What the operator sees: a device that is still opening for the first
    /// time is not lost.
    pub fn is_lost(&self) -> bool {
        self.told_lost
    }

    pub fn take_peaks(&self) -> Vec<f32> {
        let mut peaks = self.handle.take_peaks();
        peaks.truncate(usize::from(self.channels));
        peaks
    }

    pub fn xruns(&self) -> u64 {
        self.link.xruns.load(Ordering::Relaxed)
    }

    /// How long the device takes to play what it is given.
    pub fn latency(&self) -> Option<Duration> {
        let stream = self.stream.as_ref()?;
        let rate = f64::from(stream.config().sample_rate.max(1));
        stream
            .latency_frames()
            .map(|frames| Duration::from_secs_f64(f64::from(frames) / rate))
    }

    /// Looks after the device.
    pub fn tick(&mut self, config: &Config, now: Instant) -> Change {
        self.handle.collect();
        let mut change = self.take_opened(now);
        if self.stream.is_some()
            && (self.link.lost.load(Ordering::Acquire) || self.stalled(config, now))
        {
            self.lose(config, now);
        }
        if self.stream.is_none() {
            if !self.opening && now >= self.retry_at {
                self.open(config, now);
                let opened = self.take_opened(now);
                change.opened |= opened.opened;
                change.rate |= opened.rate;
            }
            self.run_clock(now);
        }
        // The first opening has the time of a retry to finish.
        let unknown = self.first && self.opening && now < self.retry_at;
        let lost = self.stream.is_none() && !unknown;
        if lost != self.told_lost {
            self.told_lost = lost;
            change.lost = Some(lost);
        }
        if !self.told_refused && self.link.refused.load(Ordering::Acquire) {
            self.told_refused = true;
            change.refused = true;
        }
        change
    }

    /// A device that stopped asking for sound without saying a word.
    fn stalled(&mut self, config: &Config, now: Instant) -> bool {
        let blocks = self.link.blocks.load(Ordering::Acquire);
        if blocks != self.seen.0 {
            self.seen = (blocks, now);
        }
        let limit = Duration::from_millis(config.output.stall_ms.into());
        !limit.is_zero() && now.saturating_duration_since(self.seen.1) > limit
    }

    fn lose(&mut self, config: &Config, now: Instant) {
        self.link.generation.fetch_add(1, Ordering::AcqRel);
        self.link.lost.store(false, Ordering::Release);
        if let Some(stream) = self.stream.take() {
            self.away(move || drop(stream));
        }
        self.start_clock(config, now);
        self.retry_at = now + Duration::from_millis(config.output.retry_ms.into());
    }

    fn start_clock(&mut self, config: &Config, now: Instant) {
        let block = config.output.buffer_frames.max(1);
        let period = Duration::from_secs_f64(f64::from(block) / f64::from(self.rate.max(1)));
        self.clock = Some(Pacer::new(period, now));
        self.blocks_at_loss = self.link.blocks.load(Ordering::Acquire);
        self.scratch = vec![0.0; block as usize * usize::from(LEAST_CHANNELS)];
    }

    /// Renders what the lost device would have played. It stops as soon as
    /// the returned device asks for its first block.
    fn run_clock(&mut self, now: Instant) {
        if self.link.blocks.load(Ordering::Acquire) != self.blocks_at_loss {
            return;
        }
        let Some(clock) = &mut self.clock else {
            return;
        };
        let mut mixer = self.mixer.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            let due = clock.blocks_due(now);
            if due == 0 {
                break;
            }
            for _ in 0..due {
                mixer.render(&mut self.scratch, usize::from(LEAST_CHANNELS));
            }
        }
        drop(mixer);
        self.handle.collect();
    }

    fn open(&mut self, config: &Config, now: Instant) {
        self.retry_at = now + Duration::from_millis(config.output.retry_ms.into());
        let Some(backend) = self.backend.clone() else {
            return;
        };
        self.opening = true;
        let device = DeviceId(self.device.device.clone());
        let generation = self.link.generation.load(Ordering::Acquire);
        let (mixer, link) = (self.mixer.clone(), self.link.clone());
        let output = config.output.clone();
        let answer = self.opened.0.clone();
        self.away(move || {
            let opened = open_device(&*backend, &device, &output, || {
                let renderer = BusRenderer {
                    mixer: mixer.clone(),
                    link: link.clone(),
                    generation,
                };
                let errors = Errors {
                    link: link.clone(),
                    generation,
                };
                (Box::new(renderer), Arc::new(errors))
            });
            let _ = answer.send((generation, opened));
        });
    }

    fn take_opened(&mut self, now: Instant) -> Change {
        let mut change = Change::default();
        while let Ok((generation, opened)) = self.opened.1.try_recv() {
            self.opening = false;
            self.first = false;
            match opened {
                Ok(open) if generation == self.link.generation.load(Ordering::Acquire) => {
                    let rate = open.stream.config().sample_rate;
                    change.opened = true;
                    change.rate |= rate != self.rate;
                    self.rate = rate;
                    self.channels = open.channels;
                    self.name = open.name;
                    self.stream = Some(open.stream);
                    self.clock = None;
                    self.seen = (self.link.blocks.load(Ordering::Acquire), now);
                }
                Ok(open) => self.away(move || drop(open.stream)),
                Err(error) => {
                    tracing::warn!(device = self.name, %error, "the device cannot be opened");
                }
            }
        }
        change
    }

    fn away(&self, work: impl FnOnce() + Send + 'static) {
        if !self.threads {
            work();
            return;
        }
        let spawned = std::thread::Builder::new()
            .name("fl-device".to_owned())
            .spawn(work);
        if let Err(error) = spawned {
            tracing::error!(%error, "no thread for the device");
        }
    }
}

/// Opens every channel of the device.
fn open_device(
    backend: &dyn AudioBackend,
    device: &DeviceId,
    output: &fl_model::OutputConfig,
    ends: impl Fn() -> (Box<BusRenderer>, Arc<Errors>),
) -> Opened {
    let listed = backend.enumerate_devices()?;
    let listed = listed.into_iter().find(|info| info.id == *device);
    let (name, most, rates) = match listed {
        Some(info) => (info.name, info.channels, info.sample_rates),
        // Android has one that follows what the system chooses, and does not
        // list it.
        None if backend.default_device().as_ref() == Some(device) => {
            (String::new(), LEAST_CHANNELS, Vec::new())
        }
        None => return Err(BackendError::DeviceNotFound(device.clone())),
    };
    let mut last = BackendError::DeviceNotFound(device.clone());
    // Some systems announce more channels than they open.
    for channels in [most.max(1), most.clamp(1, LEAST_CHANNELS)] {
        let config = StreamConfig {
            sample_rate: nearest_rate(&rates, output.sample_rate),
            buffer_frames: output.buffer_frames,
            channels,
            exclusive: false,
            dsd: None,
            exact_buffer: false,
            shared_buffer_us: 0,
        };
        let (renderer, errors) = ends();
        match backend.open_output(device, config, renderer, errors) {
            Ok(stream) => {
                return Ok(Open {
                    stream,
                    name,
                    channels,
                });
            }
            Err(error) => last = error,
        }
    }
    Err(last)
}

/// The rate of a device that is nearest to the wanted one. A device that
/// tells nothing is asked for the wanted one.
fn nearest_rate(ranges: &[(u32, u32)], wanted: u32) -> u32 {
    ranges
        .iter()
        .filter(|(low, high)| low <= high)
        .map(|(low, high)| wanted.clamp(*low, *high))
        .min_by_key(|rate| rate.abs_diff(wanted))
        .unwrap_or(wanted)
}

impl Drop for Bus {
    fn drop(&mut self) {
        self.link.generation.fetch_add(1, Ordering::AcqRel);
        if let Some(stream) = self.stream.take() {
            self.away(move || drop(stream));
        }
    }
}

/// Milliseconds in frames, at least one.
pub(crate) fn frames(ms: u32, rate: u32) -> u32 {
    let frames = u64::from(ms) * u64::from(rate) / 1000;
    u32::try_from(frames).unwrap_or(u32::MAX).max(1)
}

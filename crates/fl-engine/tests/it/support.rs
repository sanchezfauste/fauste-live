use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crossbeam_channel::Sender;
use fc_backends::{AudioBackend, DeviceId, OfflineBackend, OfflineDevice};
use fl_engine::director::{Director, EngineNotice, Setup, State};
use fl_engine::reader::Readers;
use fl_model::{
    AudioCue, Command, Config, CueId, CueKind, DeviceRef, Level, Live, Media, NewCue, Outgoing,
    OutputId, Patch, Route, Send, Show, Wall,
};

/// The value of frame `i` in the files of [`indexed_wav`]: exact in 16 bits,
/// and different from its neighbours.
pub fn sample(i: usize) -> f32 {
    ((i % 20_000) + 1) as f32 / 32_768.0
}

/// A stereo WAV file whose left side tells the frame; the right one is its
/// opposite.
pub fn indexed_wav(dir: &Path, name: &str, rate: u32, frames: usize) -> PathBuf {
    let path = dir.join(name);
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(&path, spec).unwrap();
    for i in 0..frames {
        let value = (i % 20_000) as i16 + 1;
        writer.write_sample(value).unwrap();
        writer.write_sample(-value).unwrap();
    }
    writer.finalize().unwrap();
    path
}

/// Six channels, each with a value of its own: 0.1, 0.2… 0.6.
pub fn six(dir: &Path, rate: u32, frames: usize) -> PathBuf {
    let path = dir.join("six.wav");
    let spec = hound::WavSpec {
        channels: 6,
        sample_rate: rate,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut writer = hound::WavWriter::create(&path, spec).unwrap();
    for _ in 0..frames {
        for channel in 1..=6_u8 {
            writer.write_sample(f32::from(channel) / 10.0).unwrap();
        }
    }
    writer.finalize().unwrap();
    path
}

/// The left side of an interleaved buffer.
pub fn channel(out: &[f32], channel: usize, channels: usize) -> Vec<f32> {
    out.iter()
        .skip(channel)
        .step_by(channels)
        .copied()
        .collect()
}

pub const RATE: u32 = 8000;
/// Frames of a block: 10 ms.
pub const BLOCK: usize = 80;

/// The frame that a sample of [`indexed_wav`] comes from.
pub fn frame_of(value: f32) -> usize {
    ((value * 32_768.0).round() as usize).wrapping_sub(1)
}

/// A director over offline devices, with the time and the work of its
/// threads in the hands of the test.
pub struct Rig {
    pub dir: tempfile::TempDir,
    pub backend: OfflineBackend,
    pub show: Show,
    pub patch: Patch,
    pub config: Config,
    /// Where the messages to other devices are left.
    pub messages: Option<Sender<Outgoing>>,
    pub now: Instant,
}

/// The rig once the show is open.
pub struct Running {
    /// What the clock of the computer says.
    pub wall: Arc<Mutex<Wall>>,
    pub director: Director,
    pub backend: OfflineBackend,
    pub now: Instant,
    pub notices: Vec<EngineNotice>,
    _dir: tempfile::TempDir,
}

pub fn device_ref(id: &str) -> DeviceRef {
    DeviceRef {
        backend: "offline".into(),
        device: id.into(),
    }
}

impl Rig {
    pub fn new() -> Self {
        let mut config = Config::default();
        config.go.min_interval_ms = 0;
        config.output.sample_rate = RATE;
        config.output.buffer_frames = BLOCK as u32;
        config.preload.whole_secs = 1;
        config.preload.head_secs = 1;
        config.preload.buffer_secs = 1;
        let backend = OfflineBackend::new();
        backend.add_device("main", 2);
        Self {
            dir: tempfile::tempdir().unwrap(),
            backend,
            show: Show::new("Test"),
            patch: Patch::default(),
            config,
            messages: None,
            now: Instant::now(),
        }
    }

    /// An audio cue of `frames` frames into the first output.
    pub fn cue(&mut self, frames: usize) -> CueId {
        let name = format!("{}.wav", self.show.cues.len());
        let file = indexed_wav(self.dir.path(), &name, RATE, frames);
        self.cue_of(file)
    }

    pub fn cue_of(&mut self, file: PathBuf) -> CueId {
        let audio = AudioCue::new(file, &self.show);
        self.show.push(NewCue::new("", CueKind::Audio(audio)))
    }

    /// An audio cue into the outputs given.
    pub fn cue_into(&mut self, frames: usize, outputs: &[OutputId]) -> CueId {
        let name = format!("{}.wav", self.show.cues.len());
        let file = indexed_wav(self.dir.path(), &name, RATE, frames);
        let mut audio = AudioCue::new(file, &self.show);
        audio.sends = outputs
            .iter()
            .map(|output| Send {
                output: *output,
                level: Level::UNITY,
            })
            .collect();
        self.show.push(NewCue::new("", CueKind::Audio(audio)))
    }

    pub fn route(&mut self, output: OutputId, device: &str, channels: &[u16]) {
        let route = Route {
            device: device_ref(device),
            channels: channels.to_vec(),
        };
        self.patch.set(output, Some(route));
    }

    /// Opens the show without doing any of the work of the readers.
    pub fn open(self) -> Running {
        let backend = Arc::new(self.backend.clone());
        self.open_on(backend)
    }

    /// The same with the devices of another backend.
    pub fn start_on(self, backend: Arc<dyn AudioBackend>) -> Running {
        let mut running = self.open_on(backend);
        running.settle();
        running
    }

    fn open_on(self, backend: Arc<dyn AudioBackend>) -> Running {
        let wall = Arc::new(Mutex::new(Wall { day: 0, ms: 0 }));
        let said = wall.clone();
        let setup = Setup {
            live: Live::new(self.show, None),
            patch: self.patch,
            config: self.config,
            backends: vec![backend],
            default_device: Some(device_ref("main")),
            readers: Readers::by_hand(),
            clock: Box::new(move || *said.lock().unwrap()),
            messages: self.messages,
            threads: false,
        };
        Running {
            director: Director::new(setup, self.now),
            backend: self.backend,
            now: self.now,
            notices: Vec::new(),
            wall,
            _dir: self.dir,
        }
    }

    /// Opens the show and prepares its cues.
    pub fn start(self) -> Running {
        let mut running = self.open();
        running.settle();
        running
    }
}

impl Running {
    pub fn tick(&mut self) {
        self.director.readers().run();
        self.director.tick(self.now);
        self.notices.extend(self.director.take_notices());
    }

    /// Prepares everything that can be, in no time.
    pub fn settle(&mut self) {
        for _ in 0..30 {
            self.tick();
        }
    }

    pub fn state(&self) -> State {
        self.director.state(self.now)
    }

    pub fn apply(&mut self, command: Command) {
        self.director.apply(command, self.now, self.now);
        self.notices.extend(self.director.take_notices());
    }

    pub fn go(&mut self) {
        self.apply(Command::Go { repeat: false });
    }

    /// Lets `blocks` blocks go by and returns what `device` played, in
    /// silence while it is not open. Every other device plays too.
    pub fn hear(&mut self, device: &str, blocks: usize) -> Vec<f32> {
        let mut heard = Vec::new();
        for _ in 0..blocks {
            self.now += Duration::from_millis(10);
            self.tick();
            for info in self.backend.enumerate_devices().unwrap() {
                let out = self.backend.device(&info.id).unwrap().render(BLOCK);
                if info.id.0 == device {
                    let silence = vec![0.0; BLOCK * usize::from(info.channels)];
                    heard.extend(out.unwrap_or(silence));
                }
            }
        }
        self.director.tick(self.now);
        self.notices.extend(self.director.take_notices());
        heard
    }

    /// The left side of `main`.
    pub fn left(&mut self, blocks: usize) -> Vec<f32> {
        channel(&self.hear("main", blocks), 0, 2)
    }

    pub fn device(&self, id: &str) -> OfflineDevice {
        self.backend.device(&DeviceId(id.into())).unwrap()
    }

    pub fn media(&self, cue: CueId) -> Media {
        self.director.live().media(cue)
    }
}

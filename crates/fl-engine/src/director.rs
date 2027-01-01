//! Runs the show: it takes the actions of `fl-model` to the mixers, keeps
//! the next cues ready, and follows what sounds. It waits for nobody.

use std::collections::{HashMap, HashSet};
use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crossbeam_channel::Sender;
use fc_backends::AudioBackend;
use fc_dsp::ramp::Curve as Shape;
use fl_model::{
    Action, Command, Config, CueId, CueKind, Curve, DeviceRef, Entering, Event, Going, Layout,
    Level, Live, MOST_LOOPS, Media, Mode, NextTime, Notice, Outgoing, Output, OutputId, Patch,
    Pickup, Send, Show, Strip, Unsent, VoiceId, Wall,
};
use serde::{Deserialize, Serialize};

use crate::bus::{Bus, Change, frames};
use crate::clip::{Clip, Moment, Place};
use crate::join::Joined;
use crate::listen::{Listen, ListenNotice, ListenState};
use crate::mixer::{Mix, Pan, Shared, Voice};
use crate::reader::{Job, Key, PREPARERS, Readers};
use crate::tone::Tone;

/// How often a broken file is tried again.
const BROKEN_RETRY: Duration = Duration::from_secs(5);
/// How many of the next pictures are said.
const NEXT_SEEN: usize = 2;
/// How far ahead a sound that moves to another device is prepared.
const MOVE_AHEAD: f64 = 0.3;
/// How far ahead a sound that moves between outputs is told where to be. It
/// is told again at every look, twice in this one. The mixer does the rest in
/// a straight line, so a look that comes late is not heard. A change of the
/// level of the output joins the way in two or three of them (R142).
const ROUTE_AHEAD_MS: u32 = 20;

/// What the operator must see.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineNotice {
    Show(Notice),
    /// R23: these outputs have no sound until the device returns.
    DeviceLost {
        device: DeviceRef,
        name: String,
        outputs: Vec<OutputId>,
    },
    DeviceBack {
        device: DeviceRef,
    },
    /// The system refused real-time priority for the sound (E8).
    NoRealtime {
        device: DeviceRef,
    },
    /// Why a cue is broken.
    FileFailed {
        cue: CueId,
        error: String,
    },
    /// Nothing is heard in the headphones (R59).
    Listen(ListenNotice),
    /// A message did not leave (R131).
    NotSent {
        cue: CueId,
        /// Its destination.
        to: String,
        why: Unsent,
    },
}

/// Something of the show, for its report (I1).
#[derive(Debug, Clone, PartialEq)]
pub enum Happened {
    /// What the operator did. Never an edit.
    Operator(Box<Command>),
    Starts(CueId),
    Fades(CueId),
    Stops(CueId),
    /// It is no longer heard, by itself or not.
    Ends(CueId),
    /// A GO will bring it in at the end of the one that repeats.
    Enters(CueId),
    /// Another GO brought it in before that.
    EntersNow(CueId),
    /// It is on the screen.
    Shows(CueId),
    /// The screen is in black.
    Dark,
    /// Its message leaves (R128).
    Sends(CueId),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    pub at: Instant,
    pub what: Happened,
}

/// Whether a voice goes round a loop.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Looping {
    #[default]
    No,
    Yes,
    /// The pass in progress is the last one.
    Leaving,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoiceState {
    pub voice: VoiceId,
    pub cue: CueId,
    pub position_secs: f64,
    pub stopping: bool,
    /// How much is left of that stop, from 1 to 0 (U61).
    #[serde(default)]
    pub stop_left: Option<f32>,
    /// It waits where it is (R88).
    #[serde(default)]
    pub paused: bool,
    pub looping: Looping,
    /// It is heard once more when it ends (R160).
    #[serde(default)]
    pub repeats: bool,
    /// The highest sample of each side since the last state, with its fades.
    pub peaks: [f32; 2],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutputState {
    pub output: OutputId,
    pub device: DeviceRef,
    pub device_name: String,
    /// `false`: it has no patch and plays on the default device (R19).
    pub assigned: bool,
    pub lost: bool,
    /// What the device says that it adds to each GO (L2), in milliseconds.
    pub delay_ms: Option<u32>,
    /// The highest sample of each of its channels since the last state.
    pub peaks: Vec<f32>,
}

/// A delay to be told, in milliseconds. A device may measure it wrong, and
/// none adds seconds.
fn told(delay: Duration) -> Option<u32> {
    let ms = u32::try_from(delay.as_millis()).ok()?;
    (ms < 5000).then_some(ms)
}

/// The time that a GO took (spec §8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoTiming {
    pub voice: VoiceId,
    /// From the key to the director.
    pub to_director: Duration,
    /// From the key to the first block rendered.
    pub to_render: Duration,
    /// What the device adds, as it reports it.
    pub device: Option<Duration>,
}

/// A cue that will be fired.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TimerState {
    pub cue: CueId,
    pub left_secs: f64,
    /// It does not count (R89).
    #[serde(default)]
    pub paused: bool,
    /// Its time came, and it waits for its file (R44).
    pub loading: bool,
    /// What it comes after, while that counts (U53).
    #[serde(default)]
    pub after: Option<CueId>,
}

/// What must be on the screen now (R114).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScreenState {
    /// Another one each time that it changes.
    pub serial: u64,
    pub fade_ms: u32,
    /// `None`: black.
    pub shown: Option<ShownState>,
    /// What may come after it, to have it open.
    pub next: Vec<CueId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShownState {
    pub cue: CueId,
    /// What a video follows. `None`: a picture, or the last image of a video.
    pub video: Option<Playing>,
}

/// Where a video is.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Playing {
    pub secs: f64,
    pub paused: bool,
    /// It goes back from the second moment to the first one.
    pub looped: Option<(f64, f64)>,
}

/// What the interface draws.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct State {
    pub standby: Option<CueId>,
    pub waiting: Option<CueId>,
    pub mode: Mode,
    /// It will play from its row once it is loaded (R33).
    pub asked: Option<CueId>,
    /// What the operator hears in the headphones (R58).
    #[serde(default)]
    pub listening: Option<ListenState>,
    /// The output that is tried with a tone (R77).
    #[serde(default)]
    pub tone: Option<OutputId>,
    pub media: Vec<(CueId, Media)>,
    pub voices: Vec<VoiceState>,
    /// What will be fired, the soonest first (R41).
    pub timers: Vec<TimerState>,
    /// What enters when a cue that repeats ends (R84).
    #[serde(default)]
    pub entering: Option<Entering>,
    /// The times of the day that come (R104).
    #[serde(default)]
    pub times: Vec<NextTime>,
    /// They wait until the operator accepts them (R103).
    #[serde(default)]
    pub times_wait: bool,
    /// The groups in order that are going (R100).
    #[serde(default)]
    pub going: Vec<Going>,
    #[serde(default)]
    pub screen: ScreenState,
    /// The next GO ends the pass of this one, and fires nothing yet (R83).
    #[serde(default)]
    pub holding: Option<CueId>,
    /// How much is left of a **Fade stop all**, from 1 to 0 (U61).
    #[serde(default)]
    pub stop_all_left: Option<f32>,
    pub outputs: Vec<OutputState>,
    pub last_go: Option<GoTiming>,
    /// Blocks in which a file did not arrive in time, since the start.
    pub starved: u64,
    pub xruns: u64,
}

/// The clips of a cue, one for each device it plays on.
#[derive(Default)]
pub(crate) struct Prepared {
    pub clips: Vec<(DeviceRef, Job, Clip)>,
}

pub(crate) enum Purpose {
    Cue {
        cue: CueId,
        device: DeviceRef,
    },
    /// A sound that goes on in another device.
    Move {
        voice: VoiceId,
        device: DeviceRef,
        /// The seconds of sound at which it will start.
        elapsed: f64,
    },
    /// A sound that goes to another moment (R34).
    Seek {
        voice: VoiceId,
        device: DeviceRef,
    },
    /// What a sound that repeats goes on with (R160).
    Again {
        voice: VoiceId,
        device: DeviceRef,
    },
    /// For the headphones of the operator (R58).
    Listen,
}

impl Purpose {
    /// The voice that it is for.
    pub fn voice(&self) -> Option<VoiceId> {
        match self {
            Self::Cue { .. } | Self::Listen => None,
            Self::Move { voice, .. } | Self::Seek { voice, .. } | Self::Again { voice, .. } => {
                Some(*voice)
            }
        }
    }
}

pub(crate) struct Pending {
    pub purpose: Purpose,
    job: Job,
}

/// What a part goes on with if its voice repeats.
#[derive(Debug, Default)]
pub(crate) enum NextPass {
    #[default]
    NotAsked,
    /// It comes, or it could not be read.
    Asked,
    /// In the mixer, with where it starts.
    Ready(Arc<Shared>, Place),
}

/// A voice on one device.
pub(crate) struct Part {
    pub device: DeviceRef,
    pub rate: u32,
    pub shared: Arc<Shared>,
    /// The seconds of sound at which its clip starts.
    pub from_secs: f64,
    /// The loops of its voice that were over there.
    pub loops_over: usize,
    pub starved: u64,
    /// Its device changed its rate: another part takes its place.
    pub replaced: bool,
    pub again: NextPass,
}

impl Part {
    /// From the start of its clip.
    pub fn new(device: DeviceRef, rate: u32, shared: Arc<Shared>) -> Self {
        Self {
            device,
            rate,
            shared,
            from_secs: 0.0,
            loops_over: 0,
            starved: 0,
            replaced: false,
            again: NextPass::NotAsked,
        }
    }
}

pub(crate) struct Sounding {
    pub voice: VoiceId,
    pub cue: CueId,
    pub parts: Vec<Part>,
    pub fade: Fade,
    /// Where it goes, with what each output is moving (R139).
    pub ways: Vec<Way>,
    /// What another cue lowers it (R55).
    pub duck: Fade,
    /// What it plays of the file, from its start or from where it was taken.
    pub place: Place,
    /// The loops that it was asked to leave, in order.
    pub leaves: Vec<Leave>,
    /// Its fades wait since then.
    pub paused: Option<Instant>,
    pub seek: Option<Seek>,
}

/// An order to leave a loop. Times are in seconds of sound.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Leave {
    index: usize,
    /// With the first pass that ends after this.
    from: f64,
    /// When that pass ends.
    end: f64,
    /// Also those that follow it (R149).
    all: bool,
}

impl Leave {
    fn is_of(&self, index: usize) -> bool {
        self.index == index || self.all && self.index < index
    }
}

/// The clips of a moment of the file, until those of every device are ready.
pub(crate) struct Seek {
    secs: f64,
    clips: Vec<(DeviceRef, u32, Clip)>,
}

/// The level of a voice, followed here to continue it on another device.
#[derive(Clone, Copy)]
pub(crate) struct Fade {
    from: f32,
    to: f32,
    start: Instant,
    ms: u32,
    curve: Shape,
    stop: bool,
}

impl Fade {
    pub fn hold(level: f32, now: Instant) -> Self {
        Self {
            from: level,
            to: level,
            start: now,
            ms: 0,
            curve: Shape::Linear,
            stop: false,
        }
    }

    /// The level at `now` and the milliseconds left.
    /// It faded to its stop.
    pub fn is_out(&self, now: Instant) -> bool {
        self.stop && self.at(now).1 == 0
    }

    fn at(&self, now: Instant) -> (f32, u32) {
        let gone = now.saturating_duration_since(self.start).as_millis();
        let gone = u32::try_from(gone).unwrap_or(u32::MAX).min(self.ms);
        let left = self.ms - gone;
        if left == 0 {
            return (self.to, 0);
        }
        // The curves of the ramps of the mixer.
        let t = (f64::from(gone) / f64::from(self.ms)) as f32;
        let shaped = match self.curve {
            Shape::Linear => t,
            Shape::EqualPower if self.to >= self.from => (t * FRAC_PI_2).sin(),
            Shape::EqualPower => 1.0 - (t * FRAC_PI_2).cos(),
        };
        (self.from + (self.to - self.from) * shaped, left)
    }
}

/// A voice into an output.
pub(crate) struct Way {
    /// Where it is, or is going.
    send: Send,
    level: Fade,
    sides: [Fade; 2],
}

/// The gains into an output at a moment.
#[derive(Clone, Copy)]
pub(crate) struct Gains {
    pub output: OutputId,
    /// Without its balance, for one of one channel (R141).
    pub level: f32,
    pub sides: [f32; 2],
}

impl From<&Send> for Gains {
    fn from(send: &Send) -> Self {
        let level = send.level.gain();
        Self {
            output: send.output,
            level,
            sides: send.balance.gains().map(|side| side * level),
        }
    }
}

impl Way {
    pub fn hold(send: Send, now: Instant) -> Self {
        let gains = Gains::from(&send);
        Self {
            send,
            level: Fade::hold(gains.level, now),
            sides: gains.sides.map(|side| Fade::hold(side, now)),
        }
    }

    fn at(&self, now: Instant) -> Gains {
        let [left, right] = &self.sides;
        Gains {
            output: self.send.output,
            level: self.level.at(now).0,
            sides: [left.at(now).0, right.at(now).0],
        }
    }

    fn moves(&self, now: Instant) -> bool {
        self.level.at(now).1 > 0
    }

    /// Goes to another one from where it is.
    fn go(&mut self, send: Send, ms: u32, curve: Shape, now: Instant) {
        let (from, to) = (self.at(now), Gains::from(&send));
        let fade = |from, to| Fade {
            from,
            to,
            start: now,
            ms,
            curve,
            stop: false,
        };
        let ([l, r], [to_l, to_r]) = (from.sides, to.sides);
        self.send = send;
        self.level = fade(from.level, to.level);
        self.sides = [fade(l, to_l), fade(r, to_r)];
    }
}

impl Sounding {
    /// Where it goes.
    fn sends(&self) -> Vec<Send> {
        self.ways.iter().map(|way| way.send).collect()
    }

    /// Its gains into each output after `ms`. While it is paused they wait.
    fn gains(&self, now: Instant, ms: u32) -> Vec<Gains> {
        let after = Duration::from_millis(ms.into());
        let at = self.moment(now)
            + if self.paused.is_some() {
                Duration::ZERO
            } else {
                after
            };
        self.ways.iter().map(|way| way.at(at)).collect()
    }

    fn moves(&self, now: Instant) -> bool {
        let now = self.moment(now);
        self.ways.iter().any(|way| way.moves(now))
    }

    /// The loudest of its parts: they play the same on each device.
    fn take_peaks(&self) -> [f32; 2] {
        let peaks = self.parts.iter().map(|part| part.shared.take_peaks());
        peaks.fold([0.0; 2], |[l, r], [left, right]| {
            [l.max(left), r.max(right)]
        })
    }

    /// When it left a loop, or will leave it. `first_end`: when its first pass
    /// ends.
    fn left(&self, index: usize, first_end: f64) -> Option<f64> {
        let left = |part: &Part| {
            let frames = part.shared.left(index.checked_sub(part.loops_over)?)?;
            Some(part.from_secs + frames as f64 / f64::from(part.rate.max(1)))
        };
        let planned = || {
            let leave = self.leaves.iter().rfind(|leave| leave.is_of(index))?;
            Some(if leave.index == index {
                leave.end
            } else {
                first_end
            })
        };
        self.parts.iter().find_map(left).or_else(planned)
    }

    /// Where it is after some seconds of sound.
    fn moment_of(&self, elapsed: f64) -> Moment {
        self.place.at(elapsed, &|index, end| self.left(index, end))
    }

    /// The moment of its fades, which wait while it is paused.
    pub fn moment(&self, now: Instant) -> Instant {
        self.paused.map_or(now, |since| since.min(now))
    }

    /// Where it is in the file.
    pub fn position_secs(&self) -> f64 {
        self.moment_of(self.elapsed()).secs
    }

    fn looping(&self) -> Looping {
        match self.moment_of(self.elapsed()).lap {
            None => Looping::No,
            Some(lap) if self.leaves.iter().any(|leave| leave.is_of(lap.index)) => Looping::Leaving,
            Some(_) => Looping::Yes,
        }
    }

    /// The seconds that have sounded since it started or was moved.
    fn elapsed(&self) -> f64 {
        let position = |part: &Part| {
            part.from_secs + part.shared.position() as f64 / f64::from(part.rate.max(1))
        };
        // A part that waits for its moment is ahead of the sound.
        let started = |part: &&Part| part.shared.started().is_some();
        let parts = self.parts.iter().filter(started);
        parts.map(position).fold(0.0, f64::max)
    }
}

pub struct Director {
    live: Live,
    patch: Patch,
    config: Config,
    backends: Vec<Arc<dyn AudioBackend>>,
    /// Decided once: the sound never follows a change of the system's
    /// default device by itself (R25).
    default_device: DeviceRef,
    /// Where the faders of the controllers are (R164).
    pickups: HashMap<OutputId, Pickup>,
    pub(crate) buses: Vec<Bus>,
    readers: Readers,
    clock: Clock,
    messages: Option<Sender<Outgoing>>,
    threads: bool,
    epoch: Instant,
    selected: Option<CueId>,
    pub(crate) prepared: HashMap<CueId, Prepared>,
    pub(crate) pending: HashMap<Key, Pending>,
    next_key: Key,
    broken_until: HashMap<CueId, Instant>,
    /// The files that changed during the show.
    changed: HashSet<std::path::PathBuf>,
    pub(crate) sounding: Vec<Sounding>,
    pub(crate) joined: Option<Joined>,
    pub(crate) listen: Listen,
    pub(crate) tone: Tone,
    notices: Vec<EngineNotice>,
    records: Vec<Record>,
    /// The last one that was noted.
    screen: u64,
    last_go: Option<(Instant, Instant, VoiceId)>,
    go_timing: Option<GoTiming>,
    starved: u64,
    /// Some sound moves between outputs.
    moving: bool,
}

/// What a director starts with.
/// Asked often, in the thread of the director.
pub type Clock = Box<dyn Fn() -> Wall + std::marker::Send>;

pub struct Setup {
    pub live: Live,
    pub patch: Patch,
    pub config: Config,
    pub backends: Vec<Arc<dyn AudioBackend>>,
    /// The device of the outputs that have no patch. On a computer with no
    /// device the show runs in silence.
    pub default_device: Option<DeviceRef>,
    pub readers: Readers,
    /// What the clock of the computer says.
    pub clock: Clock,
    /// Where the messages of the cues are left. What is full is not waited
    /// for. `None`: they are only recorded.
    pub messages: Option<Sender<Outgoing>>,
    /// Opens devices on threads of their own. `false` in tests.
    pub threads: bool,
}

impl Director {
    pub fn new(setup: Setup, now: Instant) -> Self {
        let mut director = Self {
            live: setup.live,
            patch: setup.patch,
            config: setup.config,
            backends: setup.backends,
            pickups: HashMap::new(),
            default_device: setup.default_device.unwrap_or_else(|| DeviceRef {
                backend: String::new(),
                device: String::new(),
            }),
            buses: Vec::new(),
            readers: setup.readers,
            clock: setup.clock,
            messages: setup.messages,
            threads: setup.threads,
            // The times of the model start at 0, and an earlier instant may
            // not exist.
            epoch: now,
            selected: None,
            prepared: HashMap::new(),
            pending: HashMap::new(),
            next_key: 0,
            broken_until: HashMap::new(),
            changed: HashSet::new(),
            sounding: Vec::new(),
            joined: None,
            listen: Listen::default(),
            tone: Tone::default(),
            notices: Vec::new(),
            records: Vec::new(),
            screen: 0,
            last_go: None,
            go_timing: None,
            starved: 0,
            moving: false,
        };
        director.outputs_changed(now);
        director.prepare_next(now);
        director
    }

    pub fn live(&self) -> &Live {
        &self.live
    }

    pub fn patch(&self) -> &Patch {
        &self.patch
    }

    /// `asked`: when the operator did it.
    pub fn apply(&mut self, command: Command, asked: Instant, now: Instant) {
        let changes = matches!(command, Command::Edit(_) | Command::Undo | Command::Redo);
        let is_go = matches!(command, Command::Go { repeat: false });
        if matches!(
            command,
            Command::FadeStopAll | Command::Panic | Command::SetMode(Mode::Show)
        ) {
            self.stop_tone();
        }
        match &command {
            Command::Edit(_) => tracing::debug!(?command, "operator"),
            _ => tracing::info!(?command, "operator"),
        }
        if !changes && !matches!(command, Command::Go { repeat: true }) {
            self.record(
                asked.min(now),
                Happened::Operator(Box::new(command.clone())),
            );
        }
        let before = self.live.entering();
        let actions = self.live.apply(command, self.time(now), &self.config);
        if is_go {
            match (before, self.live.entering()) {
                (None, Some(next)) => self.record(now, Happened::Enters(next.cue)),
                (Some(next), None) => self.record(now, Happened::EntersNow(next.cue)),
                _ => {}
            }
            self.go_asked(&actions, asked, now);
        }
        self.run(actions, now);
        self.take_changed(now);
        if changes {
            self.outputs_changed(now);
        }
        self.prepare_next(now);
    }

    /// The cue that the operator looks at is kept ready too (E1).
    pub fn select(&mut self, cue: Option<CueId>, now: Instant) {
        self.selected = cue;
        self.prepare_next(now);
    }

    pub fn set_patch(&mut self, patch: Patch, now: Instant) {
        self.patch = patch;
        self.outputs_changed(now);
        self.prepare_next(now);
    }

    /// A change in the strip of an output (R162, R164).
    pub fn set_strip(&mut self, output: OutputId, change: Strip, now: Instant) {
        let mut patch = self.patch.clone();
        match change {
            Strip::Level(level) => patch.set_level(output, level),
            Strip::Muted(muted) => patch.set_muted(output, muted),
            Strip::TurnMute => patch.set_muted(output, !patch.is_muted(output)),
            Strip::Travel(to) => {
                let pickup = self.pickups.entry(output).or_default();
                let Some(level) = pickup.moved(to, patch.level(output)) else {
                    return;
                };
                patch.set_level(output, level);
            }
        }
        if patch != self.patch {
            self.set_patch(patch, now);
        }
    }

    /// The button of a lost device (R25). `channels`: those of `to`.
    pub fn send_elsewhere(
        &mut self,
        lost: &DeviceRef,
        to: &DeviceRef,
        channels: u16,
        now: Instant,
    ) {
        let mut patch = self.patch.clone();
        // The outputs with no patch were on it too, if it was the default.
        for output in &self.live.show().outputs {
            if patch.route(output.id).is_none() && self.default_device == *lost {
                patch.set(
                    output.id,
                    Some(fl_model::Route {
                        device: lost.clone(),
                        channels: (0..).take(output.layout.matrix().len()).collect(),
                    }),
                );
            }
        }
        patch.send_elsewhere(lost, to, channels);
        self.set_patch(patch, now);
    }

    /// Follows the devices, the files and the voices. To be called often
    /// while [`Self::is_busy`].
    pub fn tick(&mut self, now: Instant) {
        if self.live.follows_clock() {
            let due = self
                .live
                .clock((self.clock)(), self.time(now), &self.config);
            self.run(due, now);
        }
        let due = self.live.tick(self.time(now), &self.config);
        self.run(due, now);
        let mut changes: Vec<(DeviceRef, Change)> = Vec::new();
        for bus in &mut self.buses {
            changes.push((bus.device.clone(), bus.tick(&self.config, now)));
        }
        for (device, change) in changes {
            if change.rate {
                self.rate_changed(&device, now);
            }
            if change.opened {
                // The channels of a device are known when it opens.
                self.update_pans(now);
            }
            if change.refused {
                self.notices.push(EngineNotice::NoRealtime {
                    device: device.clone(),
                });
            }
            if let Some(lost) = change.lost {
                self.tell_device(device, lost);
            }
        }
        self.ask_to_listen();
        for (key, clip) in self.readers.finished() {
            self.file_finished(key, clip, now);
        }
        self.ask_for_again();
        self.follow_again(now);
        self.follow_crosses(now);
        self.follow_voices(now);
        self.follow_ways(now);
        self.follow_listening();
        self.follow_tone();
        self.follow_go();
        self.prepare_next(now);
    }

    /// Whether something moves by itself: it sounds, loads or is lost.
    pub fn is_busy(&self) -> bool {
        !self.sounding.is_empty()
            || self.listen.is_busy()
            || self.tone.is_busy()
            || self.live.next_due().is_some()
            || !self.live.timers().is_empty()
            || !self.pending.is_empty()
            || self.buses.iter().any(Bus::is_away)
    }

    /// How long until something is due, if nothing else happens.
    pub fn next_due(&self, now: Instant) -> Option<Duration> {
        let moments = [self.live.next_due(), self.live.next_time()];
        let due = moments.into_iter().flatten().min()?;
        Some(due.saturating_sub(self.time(now)))
    }

    /// Another program changed a file, or it can be read now (R79). In Show
    /// what is ready stays as it is until Rehearsal comes back: a change on
    /// the disk never holds a GO.
    pub fn file_changed(&mut self, file: &std::path::Path, now: Instant) {
        let waits = self.live.mode() == Mode::Show;
        if waits {
            self.changed.insert(file.to_owned());
        } else {
            let of_file = |pending: &Pending| {
                pending.job.file == file && matches!(pending.purpose, Purpose::Cue { .. })
            };
            self.pending.retain(|_, pending| !of_file(pending));
        }
        let cues = self.live.show().all_cues();
        let of_file = cues.filter(|cue| cue.file().is_some_and(|own| own == file));
        let again: Vec<CueId> = of_file
            .map(|cue| cue.id)
            // One that is broken has nothing to lose.
            .filter(|cue| !waits || self.live.media(*cue) == Media::Broken)
            .collect();
        for cue in again {
            if self.joined.as_ref().is_some_and(|joined| joined.cue == cue) {
                self.unjoin();
            }
            self.prepared.remove(&cue);
            self.broken_until.remove(&cue);
            self.event(Event::MediaLoading(cue), now);
        }
    }

    /// Rehearsal is back: what changed meanwhile is prepared again.
    fn take_changed(&mut self, now: Instant) {
        if self.live.mode() == Mode::Rehearsal {
            for file in std::mem::take(&mut self.changed) {
                self.file_changed(&file, now);
            }
        }
    }

    /// Takes effect at once. What a device takes when it opens waits until it
    /// opens again.
    pub fn set_config(&mut self, config: Config) {
        self.config = config;
        self.check_listening();
    }

    pub(crate) fn config(&self) -> &Config {
        &self.config
    }

    pub(crate) fn tell(&mut self, notice: EngineNotice) {
        self.notices.push(notice);
    }

    /// What was asked for that is no longer wanted.
    pub(crate) fn forget(&mut self, unwanted: impl Fn(&Purpose) -> bool) {
        self.pending.retain(|_, p| !unwanted(&p.purpose));
    }

    pub(crate) fn send_to(&mut self, device: &DeviceRef, mix: Mix) {
        if let Some(bus) = self.buses.iter_mut().find(|bus| bus.device == *device) {
            bus.send(mix);
        }
    }

    pub fn take_records(&mut self) -> Vec<Record> {
        std::mem::take(&mut self.records)
    }

    fn record(&mut self, at: Instant, what: Happened) {
        self.records.push(Record { at, what });
    }

    pub fn take_notices(&mut self) -> Vec<EngineNotice> {
        std::mem::take(&mut self.notices)
    }

    /// The readers, for a caller that does their work by hand.
    pub fn readers(&mut self) -> &mut Readers {
        &mut self.readers
    }

    pub fn state(&self, now: Instant) -> State {
        let peaks: HashMap<_, _> = self
            .buses
            .iter()
            .map(|bus| (&bus.device, bus.take_peaks()))
            .collect();
        let output_state = |output: &Output| {
            let (device, channels) = self.place(output);
            let bus = self.bus(&device);
            let all = peaks.get(&device).map(Vec::as_slice).unwrap_or_default();
            let level = |c: &u16| all.get(usize::from(*c)).copied().unwrap_or(0.0);
            OutputState {
                output: output.id,
                device_name: bus.map(|bus| bus.name.clone()).unwrap_or_default(),
                assigned: self.patch.route(output.id).is_some(),
                lost: bus.is_none_or(Bus::is_lost),
                delay_ms: bus.and_then(Bus::latency).and_then(told),
                peaks: channels.iter().map(level).collect(),
                device,
            }
        };
        let time = self.time(now);
        let voice_state = |sounding: &Sounding| {
            let voice = self.live.voices().iter().find(|v| v.id == sounding.voice);
            VoiceState {
                voice: sounding.voice,
                cue: sounding.cue,
                position_secs: sounding.position_secs(),
                stopping: voice.is_none_or(|v| v.stops_at.is_some()),
                stop_left: voice.and_then(|v| v.stop_left(time)),
                paused: voice.is_some_and(|v| v.paused),
                looping: sounding.looping(),
                repeats: voice.is_some_and(|v| v.repeats),
                peaks: sounding.take_peaks(),
            }
        };
        let timers = self.live.timers().into_iter().map(|waiting| TimerState {
            cue: waiting.cue,
            left_secs: waiting.left(time).as_secs_f64(),
            paused: waiting.paused.is_some(),
            loading: waiting.loading,
            after: waiting.after,
        });
        let show = self.live.show();
        State {
            standby: self.live.standby(),
            waiting: self.live.waiting(),
            mode: self.live.mode(),
            asked: self.live.asked(),
            listening: self.listen.state(),
            tone: self.tone.output(),
            media: show
                .all_cues()
                .map(|c| (c.id, self.live.media(c.id)))
                .collect(),
            voices: self.sounding.iter().map(voice_state).collect(),
            timers: timers.collect(),
            entering: self.live.entering(),
            times: self.live.times(),
            times_wait: self.live.times_wait(),
            going: self.live.going(),
            screen: self.screen_state(),
            holding: self.live.holding(),
            stop_all_left: self.live.stop_all_left(time),
            outputs: show.outputs.iter().map(output_state).collect(),
            last_go: self.go_timing,
            starved: self.starved,
            xruns: self.buses.iter().map(Bus::xruns).sum(),
        }
    }

    fn screen_state(&self) -> ScreenState {
        let screen = self.live.screen();
        let playing = |voice: VoiceId| {
            let sounding = self.sounding.iter().find(|s| s.voice == voice);
            let paused = self.live.voices().iter().any(|v| v.id == voice && v.paused);
            let of = |sounding: &Sounding| Playing {
                secs: sounding.position_secs(),
                paused,
                looped: match sounding.moment_of(sounding.elapsed()).lap {
                    Some(lap) => Some(lap)
                        .filter(|lap| sounding.looping() == Looping::Yes && !lap.is_last())
                        .map(|lap| (lap.span.from, lap.span.to)),
                    None => self.whole_again(sounding),
                },
            };
            sounding.map_or(
                Playing {
                    secs: 0.0,
                    paused,
                    looped: None,
                },
                of,
            )
        };
        ScreenState {
            serial: screen.serial,
            fade_ms: screen.fade_ms,
            shown: screen.shown.map(|shown| ShownState {
                cue: shown.cue,
                video: shown.voice.map(playing),
            }),
            next: self.next_seen(),
        }
    }

    /// The next cues that will put something on the screen.
    fn next_seen(&self) -> Vec<CueId> {
        let show = self.live.show();
        let mut next: Vec<CueId> = self.live.timers().iter().map(|w| w.cue).collect();
        next.extend(self.live.coming());
        if let Some(standby) = self.live.standby() {
            let (fired, after) = show.chain(standby);
            next.push(standby);
            next.extend(fired);
            next.extend(after);
        }
        let mut seen = Vec::new();
        for id in next.into_iter().flat_map(|id| self.live.needs(id)) {
            let is_seen = show.cue(id).is_some_and(|c| c.is_seen() && !c.off);
            if is_seen && !seen.contains(&id) {
                seen.push(id);
            }
        }
        seen.truncate(NEXT_SEEN);
        seen
    }

    /// Notes what is seen, for the report.
    fn record_screen(&mut self, now: Instant) {
        let screen = self.live.screen();
        if screen.serial != self.screen {
            self.screen = screen.serial;
            let what = screen.shown.map(|shown| shown.cue);
            self.record(now, what.map_or(Happened::Dark, Happened::Shows));
        }
    }

    fn time(&self, now: Instant) -> Duration {
        now.saturating_duration_since(self.epoch)
    }

    pub(crate) fn bus(&self, device: &DeviceRef) -> Option<&Bus> {
        self.buses.iter().find(|bus| bus.device == *device)
    }

    /// The start of a long file was used: it must be read again.
    pub(crate) fn must_load(&mut self, cue: CueId, now: Instant) {
        self.event(Event::MediaLoading(cue), now);
    }

    pub(crate) fn event(&mut self, event: Event, now: Instant) {
        let actions = self.live.on_event(event, self.time(now), &self.config);
        self.run(actions, now);
    }

    fn run(&mut self, actions: Vec<Action>, now: Instant) {
        for action in actions {
            match &action {
                Action::SetLevels { .. } => {}
                Action::Start { voice, cue, .. } => {
                    tracing::info!(voice = voice.0, cue = cue.0, "starts");
                }
                action => tracing::info!(?action, "show"),
            }
            self.record_action(&action, now);
            match action {
                Action::Start {
                    voice,
                    cue,
                    level,
                    sends,
                    duck,
                } => self.start(voice, cue, [level.gain(), duck.gain()], &sends, now),
                Action::Duck {
                    voice,
                    to,
                    duration_ms,
                } => self.duck(voice, to.gain(), duration_ms, now),
                Action::Fade {
                    voice,
                    to,
                    duration_ms,
                    curve,
                    stop,
                } => self.fade(voice, to.gain(), duration_ms, shape(curve), stop, now),
                Action::Stop { voice, fade_ms } => {
                    self.send(voice, |rate| Mix::Stop {
                        voice,
                        frames: frames(fade_ms, rate),
                    });
                }
                Action::Pause { voice, fade_ms } => self.pause(voice, fade_ms, now),
                Action::Resume { voice, fade_ms } => self.go_on(voice, fade_ms, now),
                Action::Route {
                    voice,
                    sends,
                    duration_ms,
                    curve,
                } => self.route(voice, sends, duration_ms, shape(curve), now),
                Action::SetLevels {
                    voice,
                    level,
                    sends,
                } => self.set_levels(voice, level.gain(), &sends, now),
                Action::Seek { voice, secs } => self.seek(voice, secs),
                Action::LeaveLoop { voice, all } => self.leave_loop(voice, all),
                Action::Repeat { voice, on } => self.send(voice, |_| Mix::Repeat { voice, on }),
                Action::Join {
                    after,
                    voice,
                    cue,
                    level,
                    sends,
                    duck,
                } => self.join(after, voice, cue, [level.gain(), duck.gain()], &sends),
                Action::Unjoin { .. } => self.unjoin(),
                Action::SilenceAll => {
                    self.stop_listening();
                    self.stop_tone();
                    self.unjoin();
                    for bus in &mut self.buses {
                        bus.send(Mix::Silence);
                    }
                    self.pending
                        .retain(|_, pending| matches!(pending.purpose, Purpose::Cue { .. }));
                }
                Action::Message { cue } => self.send_message(cue, now),
                Action::Notice(notice) => self.notices.push(EngineNotice::Show(notice)),
            }
        }
        self.record_screen(now);
    }

    fn record_action(&mut self, action: &Action, now: Instant) {
        let cue_of = |voice: &VoiceId| {
            let mut sounding = self.sounding.iter();
            sounding.find(|s| s.voice == *voice).map(|s| s.cue)
        };
        let what = match action {
            Action::Start { cue, .. } => Some(Happened::Starts(*cue)),
            Action::Fade { voice, .. } => cue_of(voice).map(Happened::Fades),
            Action::Stop { voice, .. } => cue_of(voice).map(Happened::Stops),
            Action::Message { cue } => Some(Happened::Sends(*cue)),
            _ => None,
        };
        if let Some(what) = what {
            self.record(now, what);
        }
    }

    /// Leaves a message for whoever sends it (R131).
    fn send_message(&mut self, cue: CueId, now: Instant) {
        let kind = self.live.show().cue(cue).map(|cue| &cue.kind);
        let (Some(CueKind::Message(message)), Some(messages)) = (kind, &self.messages) else {
            return;
        };
        let message = message.clone();
        let to = message.to.clone();
        let outgoing = Outgoing {
            cue,
            message,
            at: now,
        };
        if messages.try_send(outgoing).is_err() {
            let why = Unsent::Late;
            self.notices.push(EngineNotice::NotSent { cue, to, why });
        }
    }

    /// Sends a command to every device where a voice sounds.
    fn send(&mut self, voice: VoiceId, mix: impl Fn(u32) -> Mix) {
        let Some(sounding) = self.sounding.iter().find(|s| s.voice == voice) else {
            return;
        };
        for part in &sounding.parts {
            if let Some(bus) = self.buses.iter_mut().find(|b| b.device == part.device) {
                bus.send(mix(part.rate));
            }
        }
    }

    fn pause(&mut self, voice: VoiceId, fade_ms: u32, now: Instant) {
        let fade_ms = fade_ms.max(self.config.engine.declick_ms);
        if let Some(sounding) = self.sounding.iter_mut().find(|s| s.voice == voice) {
            sounding.paused = Some(now + Duration::from_millis(fade_ms.into()));
        }
        self.send(voice, |rate| Mix::Pause {
            voice,
            frames: frames(fade_ms, rate),
        });
    }

    fn go_on(&mut self, voice: VoiceId, fade_ms: u32, now: Instant) {
        if let Some(sounding) = self.sounding.iter_mut().find(|s| s.voice == voice)
            && let Some(since) = sounding.paused.take()
        {
            let late = now.saturating_duration_since(since);
            sounding.fade.start += late;
            sounding.duck.start += late;
            for way in &mut sounding.ways {
                let [left, right] = &mut way.sides;
                for fade in [&mut way.level, left, right] {
                    fade.start += late;
                }
            }
        }
        self.send(voice, |rate| Mix::Resume {
            voice,
            frames: frames(fade_ms, rate),
        });
    }

    /// `gains`: its level, and what another cue lowers it.
    fn start(&mut self, voice: VoiceId, cue: CueId, gains: [f32; 2], sends: &[Send], now: Instant) {
        if self.start_joined(voice, gains, sends, now) {
            return;
        }
        let [level, duck] = gains;
        let mut sounding = Sounding {
            voice,
            cue,
            parts: Vec::new(),
            fade: Fade::hold(level, now),
            ways: sends.iter().map(|send| Way::hold(*send, now)).collect(),
            duck: Fade::hold(duck, now),
            place: Place::default(),
            leaves: Vec::new(),
            paused: None,
            seek: None,
        };
        let mut prepared = self.prepared.remove(&cue).unwrap_or_default();
        let mut kept = Prepared::default();
        let devices = self.devices_of(sends);

        for (device, job, clip) in prepared.clips.drain(..) {
            sounding.place = clip.place.clone();
            if let Some(again) = clip.share() {
                kept.clips.push((device.clone(), job, again));
            }
            if !devices.contains(&device) {
                continue;
            }
            let pan = self.pan(&gains_of(sends), &device);
            let Some(bus) = self.buses.iter_mut().find(|bus| bus.device == device) else {
                continue;
            };
            let (part, shared) = Voice::new(voice, clip, level, pan);
            bus.send(Mix::Start(part.ducked(duck, duck, 0)));
            sounding.parts.push(Part::new(device, bus.rate, shared));
        }
        self.sounding.push(sounding);
        if kept.clips.is_empty() {
            self.must_load(cue, now);
        } else {
            self.prepared.insert(cue, kept);
        }
    }

    fn fade(&mut self, voice: VoiceId, to: f32, ms: u32, curve: Shape, stop: bool, now: Instant) {
        if let Some(sounding) = self.sounding.iter_mut().find(|s| s.voice == voice) {
            let now = sounding.moment(now);
            sounding.fade = Fade {
                from: sounding.fade.at(now).0,
                to,
                start: now,
                ms,
                curve,
                stop,
            };
        }
        self.send(voice, |rate| Mix::Level {
            voice,
            to,
            frames: frames(ms, rate),
            curve,
            stop,
        });
    }

    /// Each output goes by itself, so that several fades cross (R139).
    fn route(&mut self, voice: VoiceId, sends: Vec<Send>, ms: u32, curve: Shape, now: Instant) {
        let Some(sounding) = self.sounding.iter_mut().find(|s| s.voice == voice) else {
            return;
        };
        let at = sounding.moment(now);
        for send in sends {
            let ways = &mut sounding.ways;
            if !ways.iter().any(|way| way.send.output == send.output) {
                // From silence (R140).
                let level = Level::OFF;
                ways.push(Way::hold(Send { level, ..send }, at));
            }
            let mut there = ways.iter_mut().filter(|way| way.send.output == send.output);
            if let Some(way) = there.next() {
                way.go(send, ms, curve, at);
            }
        }
        self.update_pans(now);
        self.move_voices();
    }

    /// An edit: only what it changed leaves its way (R142).
    fn set_levels(&mut self, voice: VoiceId, level: f32, sends: &[Send], now: Instant) {
        let Some(sounding) = self.sounding.iter_mut().find(|s| s.voice == voice) else {
            return;
        };
        let at = sounding.moment(now);
        let mut old = std::mem::take(&mut sounding.ways);
        for send in sends {
            let same = old.iter().position(|way| way.send == *send);
            sounding.ways.push(match same {
                Some(index) => old.swap_remove(index),
                None => Way::hold(*send, at),
            });
        }
        if sounding.fade.to != level {
            let ms = self.config.engine.declick_ms;
            self.fade(voice, level, ms, Shape::Linear, false, now);
        }
        // The pans follow in `outputs_changed`.
    }

    /// Tells the mixers where the sounds that move are going to be.
    fn follow_ways(&mut self, now: Instant) {
        let before = self.moving;
        self.moving = self.sounding.iter().any(|sounding| sounding.moves(now));
        // Once more when the last one arrives.
        if self.moving || before {
            self.update_pans(now);
        }
    }

    pub(crate) fn duck(&mut self, voice: VoiceId, to: f32, ms: u32, now: Instant) {
        let ms = ms.max(self.config.engine.declick_ms);
        if let Some(sounding) = self.sounding.iter_mut().find(|s| s.voice == voice) {
            let now = sounding.moment(now);
            sounding.duck = Fade {
                from: sounding.duck.at(now).0,
                to,
                start: now,
                ms,
                curve: Shape::Linear,
                stop: false,
            };
        }
        self.send(voice, |rate| Mix::Duck {
            voice,
            to,
            frames: frames(ms, rate),
        });
    }

    /// The loop that sounds, or the next one, ends with its pass (R148).
    /// `all`: and each one after it (R149).
    fn leave_loop(&mut self, voice: VoiceId, all: bool) {
        let Some(sounding) = self.sounding.iter_mut().find(|s| s.voice == voice) else {
            return;
        };
        let Some(lap) = sounding.moment_of(sounding.elapsed()).lap else {
            return;
        };
        let was = sounding.leaves.last().filter(|was| was.is_of(lap.index));
        if was.is_some_and(|was| was.all || !all) {
            return;
        }
        let leave = Leave {
            index: lap.index,
            // On every device after the same pass, whatever their roundings.
            from: lap.pass_end - (lap.span.to - lap.span.from) / 2.0,
            end: lap.pass_end,
            all,
        };
        sounding.leaves.push(leave);
        for part in &sounding.parts {
            if let Some(bus) = self.buses.iter_mut().find(|b| b.device == part.device) {
                bus.send(leave_at(voice, leave, part));
            }
        }
    }

    /// Asks for the clips of another moment. The voice goes on where it is
    /// until they are all ready.
    pub(crate) fn seek(&mut self, voice: VoiceId, secs: f64) {
        let Some(sounding) = self.sounding.iter_mut().find(|s| s.voice == voice) else {
            return;
        };
        let (cue, sends) = (sounding.cue, sounding.sends());
        sounding.seek = Some(Seek {
            secs,
            clips: Vec::new(),
        });
        // What was coming for it was for another moment.
        self.pending
            .retain(|_, pending| pending.purpose.voice() != Some(voice));
        let mut asked = false;
        for device in self.devices_of(&sends) {
            if let Some(mut job) = self.job(cue, &device) {
                job.from_secs = Some(secs);
                self.submit(Purpose::Seek { voice, device }, job);
                asked = true;
            }
        }
        // Nothing will come: it must not wait for it.
        if !asked && let Some(sounding) = self.sounding.iter_mut().find(|s| s.voice == voice) {
            sounding.seek = None;
        }
    }

    /// Takes a voice to the moment that it was asked for, on every device at
    /// once.
    fn finish_seek(&mut self, voice: VoiceId, now: Instant) {
        let for_it = |pending: &Pending| pending.purpose.voice() == Some(voice);
        if self.pending.values().any(for_it) {
            return;
        }
        let Some(index) = self.sounding.iter().position(|s| s.voice == voice) else {
            return;
        };
        let Some(sounding) = self.sounding.get_mut(index) else {
            return;
        };
        let (fade, duck) = (sounding.fade, sounding.duck);
        let gains = sounding.gains(now, 0);
        let paused = sounding.paused.is_some();
        let now = sounding.moment(now);
        let Some(seek) = sounding.seek.take() else {
            return;
        };
        let goes_on = |v: &fl_model::Voice| v.id == voice && v.stops_at.is_none();
        if !self.live.voices().iter().any(goes_on) {
            return;
        }
        // A device that took another rate meanwhile needs other clips.
        let old_rate = |(device, rate, _): &(DeviceRef, u32, Clip)| {
            self.bus(device).is_some_and(|bus| bus.rate != *rate)
        };
        if seek.clips.iter().any(old_rate) {
            self.seek(voice, seek.secs);
            return;
        }
        if seek.clips.is_empty() {
            // It goes on where it is, also where a change held back meanwhile
            // takes it.
            self.move_voices();
            return;
        }
        let mut leaves = None;
        let old = self.sounding.get_mut(index).map(|sounding| {
            let all = sounding.leaves.iter().any(|leave| leave.all);
            let is_leaving = sounding.looping() == Looping::Leaving;
            let lap = sounding.moment_of(sounding.elapsed()).lap;
            let ahead = lap.map(|lap| sounding.place.loops.len() - lap.index);
            if let Some((_, _, clip)) = seek.clips.first() {
                sounding.place = clip.place.clone();
            }
            // An order for one loop is not for another (R148).
            let same = ahead == Some(sounding.place.loops.len());
            leaves = (all || is_leaving && same).then_some(all);
            sounding.leaves.clear();
            std::mem::take(&mut sounding.parts)
        });
        for part in old.unwrap_or_default() {
            if let Some(bus) = self.buses.iter_mut().find(|b| b.device == part.device) {
                bus.send(Mix::Release { voice });
            }
        }
        let (level, left) = fade.at(now);
        let (lowered, duck_left) = duck.at(now);
        for (device, _, clip) in seek.clips {
            let pan = self.pan(&gains, &device);
            let Some(bus) = self.buses.iter_mut().find(|bus| bus.device == device) else {
                continue;
            };
            let (mut part, shared) = Voice::new(voice, clip, level, pan);
            if left > 0 || fade.stop {
                part = part.fading(fade.to, frames(left, bus.rate), fade.curve, fade.stop);
            }
            part = part.ducked(lowered, duck.to, frames(duck_left, bus.rate));
            part = part.rising(frames(self.config.engine.declick_ms, bus.rate));
            if paused {
                part = part.paused();
            }
            bus.send(Mix::Start(part));
            let part = Part::new(device, bus.rate, shared);
            if let Some(sounding) = self.sounding.get_mut(index) {
                sounding.parts.push(part);
            }
        }
        // It was on its way out, and it still is.
        if let Some(all) = leaves {
            self.leave_loop(voice, all);
        }
        // The outputs may have changed while the clips came.
        self.move_voices();
    }

    /// The device and channels of an output: those of its patch, or the
    /// first ones of the default device.
    pub(crate) fn place(&self, output: &Output) -> (DeviceRef, Vec<u16>) {
        if let Some(route) = self.patch.route(output.id) {
            return (route.device.clone(), route.channels.clone());
        }
        // A mono output is heard on both sides.
        (self.default_device.clone(), vec![0, 1])
    }

    /// The gains of a cue into each channel of a device.
    pub(crate) fn pan(&self, gains: &[Gains], device: &DeviceRef) -> Pan {
        let channels = self.bus(device).map_or(2, |bus| usize::from(bus.channels));
        let mut pan = vec![[0.0_f32; 2]; channels];
        for output in &self.live.show().outputs {
            let Some(gains) = gains.iter().find(|one| one.output == output.id) else {
                continue;
            };
            let (on, places) = self.place(output);
            if on != *device {
                continue;
            }
            let rows = output.layout.matrix();
            // Its level on this computer is over that of every cue (R76).
            let gain = self.patch.gain(output.id);
            let [own_left, own_right] = match output.layout {
                Layout::Mono => [gains.level; 2],
                Layout::Stereo => gains.sides,
            };
            // A device with one channel gets the whole sound.
            let single = channels == 1 && places.len() > 1;
            for (index, place) in places.iter().enumerate() {
                if single && index > 0 {
                    break;
                }
                let row = rows.get(index).or(rows.last()).copied();
                let [left, right] = if single {
                    [0.5, 0.5]
                } else {
                    row.unwrap_or([0.0; 2])
                };
                if let Some([l, r]) = pan.get_mut(usize::from(*place)) {
                    *l += left * own_left * gain;
                    *r += right * own_right * gain;
                }
            }
        }
        pan.into()
    }

    /// The devices that a cue plays on. One with no sends still runs, in
    /// silence, on the first device.
    pub(crate) fn devices_of(&self, sends: &[Send]) -> Vec<DeviceRef> {
        let mut devices = Vec::new();
        for output in &self.live.show().outputs {
            let (device, _) = self.place(output);
            if sends.iter().any(|send| send.output == output.id) && !devices.contains(&device) {
                devices.push(device);
            }
        }
        if devices.is_empty() {
            devices.extend(self.buses.first().map(|bus| bus.device.clone()));
        }
        devices
    }

    /// After a change of the show or the patch: the devices in use, the
    /// clips that no longer serve, and where each voice sounds.
    fn outputs_changed(&mut self, now: Instant) {
        self.check_listening();
        self.check_tone();
        self.open_devices(now);

        let show = self.live.show();
        self.prepared.retain(|cue, _| show.cue(*cue).is_some());
        self.broken_until.retain(|cue, _| show.cue(*cue).is_some());
        // The model forgets the media of a cue whose file changed.
        let forgotten = |cue: &CueId| self.live.media(*cue) == Media::Loading;
        self.prepared.retain(|cue, _| !forgotten(cue));
        self.broken_until.retain(|cue, _| !forgotten(cue));

        self.check_joined();
        self.update_pans(now);
        self.move_voices();
        let wanted = self.devices_in_use();
        self.close_unused(&wanted);
    }

    pub(crate) fn open_and_close(&mut self, now: Instant) {
        self.open_devices(now);
        let wanted = self.devices_in_use();
        self.close_unused(&wanted);
    }

    fn open_devices(&mut self, now: Instant) {
        for device in &self.devices_in_use() {
            if self.bus(device).is_none() {
                let bus = Bus::new(
                    device.clone(),
                    &self.backends,
                    &self.config,
                    self.epoch,
                    now,
                    self.threads,
                );

                self.buses.push(bus);
            }
        }
    }

    pub(crate) fn devices_in_use(&self) -> Vec<DeviceRef> {
        let mut devices = Vec::new();
        for output in &self.live.show().outputs {
            let (device, _) = self.place(output);
            if !devices.contains(&device) {
                devices.push(device);
            }
        }
        for device in self.listen.devices() {
            if !devices.contains(device) {
                devices.push(device.clone());
            }
        }
        devices
    }

    /// A device returned with another rate: what sounds there goes on with
    /// clips of the new one.
    fn rate_changed(&mut self, device: &DeviceRef, now: Instant) {
        for prepared in self.prepared.values_mut() {
            prepared.clips.retain(|(on, ..)| on != device);
        }
        self.pending.retain(|_, pending| match &pending.purpose {
            Purpose::Move { device: on, .. } => on != device,
            Purpose::Cue { .. }
            | Purpose::Seek { .. }
            | Purpose::Again { .. }
            | Purpose::Listen => true,
        });
        self.listen_again(device);
        self.lost_tone(device);
        for part in self.sounding.iter_mut().flat_map(|s| &mut s.parts) {
            part.replaced |= part.device == *device;
        }
        if let Some(bus) = self.buses.iter_mut().find(|bus| bus.device == *device) {
            bus.send(Mix::Silence);
        }
        self.check_joined();
        self.move_voices();
        self.prepare_next(now);
    }

    pub(crate) fn sends_of(&self, cue: CueId) -> Vec<Send> {
        match self.live.show().cue(cue).map(|cue| &cue.kind) {
            Some(CueKind::Audio(audio)) => audio.sends.clone(),
            _ => Vec::new(),
        }
    }

    fn update_pans(&mut self, now: Instant) {
        let tone = self.tone_pan().into_iter();
        let mut pans: Vec<_> = tone.map(|(on, voice, pan)| (on, voice, pan, 0)).collect();
        for sounding in &self.sounding {
            let ms = if sounding.moves(now) {
                ROUTE_AHEAD_MS
            } else {
                0
            };
            let gains = sounding.gains(now, ms);
            for part in &sounding.parts {
                let pan = self.pan(&gains, &part.device);
                pans.push((part.device.clone(), sounding.voice, pan, ms));
            }
        }
        if let Some(joined) = &self.joined {
            let gains = gains_of(&self.sends_of(joined.cue));
            for part in &joined.parts {
                let pan = self.pan(&gains, &part.device);
                pans.push((part.device.clone(), joined.voice, pan, 0));
            }
        }
        for (device, voice, pan, ms) in pans {
            if let Some(bus) = self.buses.iter_mut().find(|bus| bus.device == device) {
                let frames = frames(ms, bus.rate);
                bus.send(Mix::Pan { voice, pan, frames });
            }
        }
    }

    /// Asks for the clips that take the voices to devices where they do not
    /// sound yet. The old part, with a pan of zeros, runs on in silence and
    /// keeps the place until its device closes.
    pub(crate) fn move_voices(&mut self) {
        let mut moves = Vec::new();
        for sounding in &self.sounding {
            let voice = self.live.voices().iter().find(|v| v.id == sounding.voice);
            if voice.is_none_or(|voice| voice.stops_at.is_some()) {
                continue;
            }
            // It will start on every device from another moment.
            if sounding.seek.is_some() {
                continue;
            }
            for device in self.devices_of(&sounding.sends()) {
                let there = |part: &Part| part.device == device && !part.replaced;
                if !sounding.parts.iter().any(there) {
                    moves.push((sounding.voice, sounding.cue, device));
                }
            }
        }
        for (voice, cue, device) in moves {
            let asked = |pending: &Pending| {
                matches!(&pending.purpose, Purpose::Move { voice: v, device: d, .. }
                    if *v == voice && *d == device)
            };
            if self.pending.values().any(asked) {
                continue;
            }
            let Some(mut job) = self.job(cue, &device) else {
                continue;
            };
            let Some(sounding) = self.sounding.iter().find(|s| s.voice == voice) else {
                continue;
            };
            // One that is paused is where it will be.
            let ahead = if sounding.paused.is_some() {
                0.0
            } else {
                MOVE_AHEAD
            };
            let elapsed = sounding.elapsed() + ahead;
            let moment = sounding.moment_of(elapsed);
            job.from_secs = Some(moment.secs);
            match moment.lap {
                None => {
                    job.part.loops.clear();
                    job.repeats = false;
                }
                // Those before it are over, whatever the roundings.
                Some(lap) if lap.index > 0 => job
                    .part
                    .loops
                    .retain(|l| f64::from(l.to_ms) / 1000.0 > lap.span.from + 0.001),
                Some(_) => {}
            }
            let purpose = Purpose::Move {
                voice,
                device,
                elapsed,
            };
            self.submit(purpose, job);
        }
    }

    /// Closes the devices that no output uses, once nothing sounds there.
    pub(crate) fn close_unused(&mut self, wanted: &[DeviceRef]) {
        let sounding = &self.sounding;
        self.buses.retain(|bus| {
            wanted.contains(&bus.device)
                || sounding
                    .iter()
                    .any(|s| s.parts.iter().any(|part| part.device == bus.device))
        });
        let buses = &self.buses;
        for prepared in self.prepared.values_mut() {
            prepared
                .clips
                .retain(|(device, ..)| buses.iter().any(|bus| bus.device == *device));
        }
    }

    fn tell_device(&mut self, device: DeviceRef, lost: bool) {
        tracing::warn!(?device, lost, "device");
        if !lost {
            self.notices.push(EngineNotice::DeviceBack { device });
            return;
        }
        let on_it = |output: &&Output| self.place(output).0 == device;
        let show = self.live.show();
        let outputs = show.outputs.iter().filter(on_it).map(|o| o.id).collect();
        let outputs: Vec<OutputId> = outputs;
        let name = self.bus(&device).map(|bus| bus.name.clone());
        self.lost_listening(&device);
        self.lost_tone(&device);
        // Nothing of the show was on it.
        if outputs.is_empty() {
            return;
        }
        self.notices.push(EngineNotice::DeviceLost {
            device,
            name: name.unwrap_or_default(),
            outputs,
        });
    }

    pub(crate) fn job(&self, cue: CueId, device: &DeviceRef) -> Option<Job> {
        let preload = &self.config.preload;
        let cue = self.live.show().cue(cue)?;
        let CueKind::Audio(audio) = &cue.kind else {
            return None;
        };
        Some(Job {
            file: audio.file.clone(),
            rate: self.bus(device)?.rate,
            from_secs: None,
            part: audio.part.clone(),
            repeats: cue.repeats(),
            channels: audio.channels.as_deref().cloned(),
            head_secs: preload.head_secs,
            whole_secs: preload.whole_secs,
            buffer_secs: preload.buffer_secs,
        })
    }

    pub(crate) fn submit(&mut self, purpose: Purpose, job: Job) {
        let key = self.next_key;
        self.next_key += 1;
        self.readers.submit(key, job.clone());
        self.pending.insert(key, Pending { purpose, job });
    }

    /// The cues to keep ready, the most urgent first (E1), and how many of
    /// them are never left out.
    fn wanted_cues(&self) -> (Vec<CueId>, usize) {
        let show: &Show = self.live.show();
        let mut wanted: Vec<CueId> = Vec::new();
        // The files that a cue needs: its own, or those of its group.
        let add = |id: CueId, wanted: &mut Vec<CueId>| {
            for id in self.live.needs(id) {
                let has_file = show
                    .cue(id)
                    .is_some_and(|cue| !cue.off && cue.file().is_some());
                if has_file && !wanted.contains(&id) {
                    wanted.push(id);
                }
            }
        };
        // What the operator wants to hear now goes before all.
        let urgent = self.live.asked().into_iter().chain(self.live.standby());
        for cue in urgent {
            add(cue, &mut wanted);
        }
        // Without them their chain would wait for ever.
        for waiting in self.live.timers() {
            add(waiting.cue, &mut wanted);
        }
        // Its time does not wait (R105).
        for next in self.live.times().iter().filter(|next| !next.cancelled) {
            add(next.cue, &mut wanted);
        }
        let urgent = wanted.len().max(1);
        for cue in self.live.coming() {
            add(cue, &mut wanted);
        }
        // The next ones that need a file, after the standby.
        let from = self.live.standby().and_then(|id| show.position(id));
        let following = show.cues.iter().skip(from.unwrap_or(show.cues.len()));
        let mut near = Vec::new();
        for cue in following {
            if near.len() > self.config.preload.cues as usize {
                break;
            }
            add(cue.id, &mut near);
        }
        for cue in near.into_iter().chain(self.selected) {
            add(cue, &mut wanted);
        }
        // The panel, with what is left (R48).
        let ready = self.config.panel.ready as usize;
        for button in show.panel.iter().take(ready) {
            add(button.cue.id, &mut wanted);
        }
        (wanted, urgent)
    }

    /// Drops what is no longer near and asks for what is missing.
    fn prepare_next(&mut self, now: Instant) {
        let (wanted, urgent) = self.wanted_cues();
        // A cue that sounds shares its memory: kept, it can be repeated at once.
        let sounding = self.sounding.iter().map(|s| s.cue);
        let near: HashSet<CueId> = wanted.iter().copied().chain(sounding).collect();
        // Neither does one that was prepared for another part of its file.
        let stale = |cue: &CueId, prepared: &Prepared| {
            let mut clips = prepared.clips.iter();
            clips.any(|(device, job, _)| self.job(*cue, device).is_some_and(|now| now != *job))
        };
        let far: Vec<CueId> = self
            .prepared
            .iter()
            .filter(|(cue, prepared)| !near.contains(cue) || stale(cue, prepared))
            .map(|(cue, _)| *cue)
            .collect();
        for cue in far {
            self.prepared.remove(&cue);
            self.event(Event::MediaLoading(cue), now);
        }

        let limit = self.config.preload.memory_mb as usize * 1024 * 1024;
        for (index, cue) in wanted.into_iter().enumerate() {
            // It has all that it needs, and it waits in the mixer.
            if self.joined.as_ref().is_some_and(|joined| joined.cue == cue) {
                continue;
            }
            let devices = self.devices_of(&self.sends_of(cue));
            let clips = self.prepared.get(&cue).map(|p| p.clips.as_slice());
            // One prepared for another part of the file does not serve.
            let has = |device: &DeviceRef| {
                let job = self.job(cue, device);
                let mut clips = clips.unwrap_or_default().iter();
                clips.any(|(d, of, _)| d == device && job.as_ref().is_none_or(|job| job == of))
            };
            let missing: Vec<DeviceRef> = devices.iter().filter(|d| !has(d)).cloned().collect();
            if missing.is_empty() {
                if self.live.media(cue) != Media::Ready {
                    self.broken_until.remove(&cue);
                    self.event(Event::MediaReady(cue), now);
                }
                continue;
            }
            if self.live.media(cue) == Media::Ready {
                self.event(Event::MediaLoading(cue), now);
            }
            if self
                .broken_until
                .get(&cue)
                .is_some_and(|until| now < *until)
            {
                continue;
            }
            for device in missing {
                let Some(job) = self.job(cue, &device) else {
                    continue;
                };
                let asked = |pending: &Pending| {
                    pending.job == job
                        && matches!(&pending.purpose, Purpose::Cue { cue: c, device: d }
                            if *c == cue && *d == device)
                };
                if self.pending.values().any(asked) {
                    continue;
                }
                if index >= urgent && self.pending.len() >= PREPARERS - 1 {
                    return;
                }
                if index >= urgent && self.memory() + worst_case(&job) > limit {
                    return;
                }
                self.submit(Purpose::Cue { cue, device }, job);
            }
        }
    }

    /// The memory of what is ready, and of what may be soon.
    fn memory(&self) -> usize {
        let clips = self.prepared.values().flat_map(|p| &p.clips);
        let ready: usize = clips.map(|(_, _, clip)| clip.bytes()).sum();
        let coming: usize = self.pending.values().map(|p| worst_case(&p.job)).sum();
        ready + coming
    }

    fn file_finished(&mut self, key: Key, clip: Result<Clip, String>, now: Instant) {
        let Some(Pending { purpose, job }) = self.pending.remove(&key) else {
            return;
        };
        match (purpose, clip) {
            (Purpose::Listen, clip) => self.listen_to(clip, job.rate, now),
            (Purpose::Cue { cue, device }, clip) => {
                // The cue may have changed meanwhile.
                if self.job(cue, &device).as_ref() != Some(&job) {
                    return;
                }
                match clip {
                    Ok(clip) => {
                        let prepared = self.prepared.entry(cue).or_default();
                        prepared.clips.retain(|(d, ..)| *d != device);
                        prepared.clips.push((device, job, clip));
                    }
                    Err(error) => {
                        if self.broken_until.insert(cue, now + BROKEN_RETRY).is_none() {
                            tracing::warn!(error, "a cue cannot be read");
                            self.notices.push(EngineNotice::FileFailed { cue, error });
                        }
                        self.event(Event::MediaBroken(cue), now);
                    }
                }
            }
            (
                Purpose::Move {
                    voice,
                    device,
                    elapsed,
                },
                Ok(clip),
            ) => {
                self.continue_on(voice, device, clip, elapsed, now);
            }
            (Purpose::Seek { voice, device }, clip) => {
                match clip {
                    Ok(clip) => {
                        let sounding = self.sounding.iter_mut().find(|s| s.voice == voice);
                        if let Some(seek) = sounding.and_then(|s| s.seek.as_mut()) {
                            seek.clips.push((device, job.rate, clip));
                        }
                    }
                    Err(error) => tracing::warn!(error, "a sound cannot go to another moment"),
                }
                self.finish_seek(voice, now);
            }
            (Purpose::Again { voice, device }, clip) => match clip {
                Ok(clip) => self.goes_on_with(voice, &device, job.rate, clip),
                Err(error) => tracing::warn!(error, "a sound cannot be heard again"),
            },
            (Purpose::Move { .. }, Err(error)) => {
                tracing::warn!(error, "a sound cannot move to another device");
            }
        }
    }

    /// A voice goes on in another device, where it is now.
    fn continue_on(
        &mut self,
        voice: VoiceId,
        device: DeviceRef,
        clip: Clip,
        from_secs: f64,
        now: Instant,
    ) {
        let stops = |v: &&fl_model::Voice| v.id == voice && v.stops_at.is_none();
        if !self.live.voices().iter().any(|v| stops(&v)) {
            return;
        }
        let Some(index) = self.sounding.iter().position(|s| s.voice == voice) else {
            return;
        };
        let Some(sounding) = self.sounding.get(index) else {
            return;
        };
        let (fade, duck) = (sounding.fade, sounding.duck);
        let gains = sounding.gains(now, 0);
        let position = sounding.elapsed();
        let passes = sounding
            .moment_of(from_secs)
            .lap
            .map_or(0, |lap| lap.passes);
        let loops_over = sounding
            .place
            .loops
            .len()
            .saturating_sub(clip.place.loops.len());
        let still = |leave: &Leave| leave.all || leave.index >= loops_over;
        let leave = sounding.leaves.last().copied().filter(still);
        let paused = sounding.paused.is_some();
        let now = sounding.moment(now);
        let pan = self.pan(&gains, &device);
        let Some(bus) = self.buses.iter_mut().find(|bus| bus.device == device) else {
            return;
        };
        let (level, left) = fade.at(now);
        let (mut part, shared) = Voice::new(voice, clip, level, pan);
        if left > 0 || fade.stop {
            part = part.fading(fade.to, frames(left, bus.rate), fade.curve, fade.stop);
        }
        let (lowered, duck_left) = duck.at(now);
        part = part.ducked(lowered, duck.to, frames(duck_left, bus.rate));
        part = part.after_passes(passes);
        if paused {
            part = part.paused();
        }
        let ahead = ((from_secs - position) * f64::from(bus.rate)).round();
        part = if ahead >= 0.0 {
            part.delayed(ahead as u64)
        } else {
            part.skipping(-ahead as u64)
        };
        bus.send(Mix::Start(part));
        let part = Part {
            device,
            rate: bus.rate,
            shared,
            from_secs,
            loops_over,
            starved: 0,
            replaced: false,
            again: NextPass::NotAsked,
        };
        if let Some(leave) = leave {
            bus.send(leave_at(voice, leave, &part));
        }
        if let Some(sounding) = self.sounding.get_mut(index) {
            sounding.parts.push(part);
        }
    }

    /// Tells when a cue of a group in order is as near its end as it takes to
    /// cross with the next one (R98).
    fn follow_crosses(&mut self, now: Instant) {
        let near = |sounding: &Sounding| {
            let (next, most) = self.live.crosses(sounding.voice)?;
            let (_, _, clip) = self.prepared.get(&next)?.clips.first()?;
            let left = |index, end| sounding.left(index, end);
            let own = sounding.place.length(&left)?;
            let shorter = clip.place.length(&|_, _| None)?.min(own);
            let left = own - sounding.elapsed();
            let is_near = left <= (f64::from(most) / 1000.0).min(shorter / 2.0);
            // With no time left it has ended.
            (is_near && left > 0.0).then_some((sounding.voice, (left * 1000.0) as u32))
        };
        let near: Vec<(VoiceId, u32)> = self.sounding.iter().filter_map(near).collect();
        for (voice, fade_ms) in near {
            self.event(Event::Crosses { voice, fade_ms }, now);
        }
    }

    fn follow_voices(&mut self, now: Instant) {
        let moving: HashSet<VoiceId> = self
            .pending
            .values()
            .filter_map(|pending| pending.purpose.voice())
            .collect();
        for sounding in &mut self.sounding {
            for part in &mut sounding.parts {
                let starved = part.shared.starved();
                if starved > part.starved {
                    tracing::warn!(cue = sounding.cue.0, starved, "a file arrives late");
                    self.starved += starved - part.starved;
                    part.starved = starved;
                }
            }
        }
        let late = self.late_again(&moving, now);
        let ended: Vec<(VoiceId, CueId)> = self
            .sounding
            .iter()
            .filter(|s| s.parts.iter().all(|part| part.shared.ended()))
            .map(|s| (s.voice, s.cue))
            .filter(|(voice, _)| !moving.contains(voice))
            .filter(|(voice, _)| !late.contains(voice))
            .collect();
        if ended.is_empty() {
            return;
        }
        self.sounding
            .retain(|s| !ended.iter().any(|(voice, _)| *voice == s.voice));
        for (voice, cue) in ended {
            tracing::info!(voice = voice.0, "ended");
            self.record(now, Happened::Ends(cue));
            self.event(Event::VoiceEnded(voice), now);
        }
        let in_use = self.devices_in_use();
        self.close_unused(&in_use);
    }

    fn go_asked(&mut self, actions: &[Action], asked: Instant, now: Instant) {
        let started = actions.iter().find_map(|action| match action {
            Action::Start { voice, .. } => Some(*voice),
            _ => None,
        });
        if let Some(voice) = started {
            self.last_go = Some((asked, now, voice));
        }
    }

    /// Notes when the last GO was first rendered.
    fn follow_go(&mut self) {
        let Some((asked, taken, voice)) = self.last_go else {
            return;
        };
        let part = self
            .sounding
            .iter()
            .find(|s| s.voice == voice)
            .and_then(|s| s.parts.first());
        let Some(part) = part else {
            self.last_go = None;
            return;
        };
        let Some(started) = part.shared.started() else {
            return;
        };
        let rendered = self.epoch + Duration::from_nanos(started);
        let timing = GoTiming {
            voice,
            to_director: taken.saturating_duration_since(asked),
            to_render: rendered.saturating_duration_since(asked),
            device: self.bus(&part.device).and_then(Bus::latency),
        };
        tracing::info!(?timing, "go");
        self.go_timing = Some(timing);
        self.last_go = None;
    }
}

pub(crate) fn gains_of(sends: &[Send]) -> Vec<Gains> {
    sends.iter().map(Gains::from).collect()
}

fn shape(curve: Curve) -> Shape {
    match curve {
        Curve::Linear => Shape::Linear,
        Curve::EqualPower => Shape::EqualPower,
    }
}

fn leave_at(voice: VoiceId, leave: Leave, part: &Part) -> Mix {
    let from = ((leave.from - part.from_secs) * f64::from(part.rate)).max(0.0) as u64;
    Mix::Leave {
        voice,
        from,
        all: leave.all,
    }
}

/// The most memory that a job may take, in bytes.
fn worst_case(job: &Job) -> usize {
    let secs = job.whole_secs.max(job.head_secs) + job.buffer_secs;
    // What follows each loop is ready too.
    let loops = job.part.loops.len().min(MOST_LOOPS);
    let clips = 1 + loops.max(usize::from(job.repeats));
    clips * secs as usize * job.rate as usize * 2 * size_of::<f32>()
}

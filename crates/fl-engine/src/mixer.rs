//! The sound of one device. [`Mixer::render`] runs on the device callback:
//! it never allocates, frees, locks, logs, does I/O or panics. Commands and
//! memory come in through one queue and memory leaves through another.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::Instant;

use fc_dsp::ramp::{Curve, Ramp};
use fl_model::VoiceId;
use rtrb::{Consumer, Producer, RingBuffer};

use crate::clip::{Clip, Looped};

/// The gains of left and right into each channel of the device.
pub type Pan = Box<[[f32; 2]]>;

/// Frames mixed at a time, whatever the block of the device.
const CHUNK: usize = 256;
/// Commands and returns that may wait. Commands are taken at every block.
const QUEUE: usize = 4096;

/// What the callback tells about a voice.
#[derive(Debug, Default)]
pub struct Shared {
    position: AtomicU64,
    started: AtomicU64,
    ended: AtomicBool,
    starved: AtomicU64,
    peaks: [AtomicU32; 2],
    /// When each of its loops was left, in order.
    left: Box<[AtomicU64]>,
}

impl Shared {
    fn of(clip: &Clip) -> Arc<Self> {
        let loops = std::iter::successors(clip.looped.as_ref(), |l| l.after.looped.as_ref());
        Arc::new(Self {
            left: loops.map(|_| AtomicU64::new(0)).collect(),
            ..Self::default()
        })
    }

    /// The frames that were played when a loop of its clip was left, the
    /// first one being 0.
    pub fn left(&self, index: usize) -> Option<u64> {
        let left = self.left.get(index)?;
        Some(left.load(Ordering::Acquire)).filter(|at| *at != 0)
    }

    /// The highest sample of each side since the last call, with the level,
    /// the fades and the stops of the voice, before it is sent anywhere.
    pub fn take_peaks(&self) -> [f32; 2] {
        let [left, right] = &self.peaks;
        [left, right].map(|peak| f32::from_bits(peak.swap(0, Ordering::Relaxed)))
    }

    /// Frames of the clip already played.
    pub fn position(&self) -> u64 {
        self.position.load(Ordering::Relaxed)
    }

    /// When its first block was rendered, in nanoseconds from the epoch of
    /// the mixer.
    pub fn started(&self) -> Option<u64> {
        Some(self.started.load(Ordering::Acquire)).filter(|at| *at != 0)
    }

    pub fn ended(&self) -> bool {
        self.ended.load(Ordering::Acquire)
    }

    /// Blocks in which the file did not arrive in time.
    pub fn starved(&self) -> u64 {
        self.starved.load(Ordering::Relaxed)
    }
}

/// What a voice goes on with at its end, once: its cue from the start (R160).
/// It has its own account of what is played, so that nothing of the pass
/// before is mixed with it.
#[derive(Debug)]
pub struct Again {
    clip: Clip,
    shared: Arc<Shared>,
}

impl Again {
    pub fn new(clip: Clip) -> (Box<Self>, Arc<Shared>) {
        let shared = Shared::of(&clip);
        let again = Self {
            clip,
            shared: shared.clone(),
        };
        (Box::new(again), shared)
    }
}

/// A voice on its way to the mixer.
#[derive(Debug)]
pub struct Voice {
    id: VoiceId,
    clip: Clip,
    /// The loop that was left, on its way back. One before it is inside.
    old: Option<Looped>,
    /// Frames of the clip already read.
    read: u64,
    /// The loop is left at the first end of a pass from this frame, and with
    /// `true` also those that follow it.
    leave: Option<(u64, bool)>,
    /// How many loops it has left.
    loops_left: usize,
    /// Frames of the head already played.
    head_at: usize,
    /// It waits for the end of this voice, and starts on the next frame (R86).
    after: Option<VoiceId>,
    /// The frame of the last block where it ended by itself.
    ended_at: Option<usize>,
    /// Frames to wait before the first one.
    delay: u64,
    /// Frames to leave out before the first one that is heard.
    skip: u64,
    level: Ramp,
    /// Stops when `level` reaches its target.
    then_stop: bool,
    /// What another cue lowers it, apart from its level and its fades.
    duck: Ramp,
    /// From 1 to 0 while it stops, and from 0 to 1 while it rises.
    stop: Ramp,
    stopping: bool,
    /// From 1 to 0 while it is paused, and back.
    hold: Ramp,
    held: bool,
    /// Another voice has its identity.
    released: bool,
    pan: Pan,
    pan_to: Option<Pan>,
    pan_ramp: Ramp,
    shared: Arc<Shared>,
    finished: bool,
    /// What it goes on with at its end, if it `repeats`.
    again: Option<Box<Again>>,
    repeats: bool,
    /// The pass that is over, on its way back.
    spent: Option<Box<Again>>,
}

impl Voice {
    pub fn new(id: VoiceId, clip: Clip, level: f32, pan: Pan) -> (Box<Self>, Arc<Shared>) {
        let shared = Shared::of(&clip);
        let voice = Self {
            id,
            clip,
            old: None,
            read: 0,
            leave: None,
            loops_left: 0,
            head_at: 0,
            after: None,
            ended_at: None,
            delay: 0,
            skip: 0,
            level: Ramp::hold(level),
            then_stop: false,
            duck: Ramp::hold(1.0),
            stop: Ramp::hold(1.0),
            stopping: false,
            hold: Ramp::hold(1.0),
            held: false,
            released: false,
            pan,
            pan_to: None,
            pan_ramp: Ramp::hold(1.0),
            shared: shared.clone(),
            finished: false,
            again: None,
            repeats: false,
            spent: None,
        };
        (Box::new(voice), shared)
    }

    /// Starts on the frame that follows the last one of another voice, when
    /// that one ends by itself, or with [`Mix::Begin`].
    pub fn after(mut self: Box<Self>, voice: VoiceId) -> Box<Self> {
        self.after = Some(voice);
        self
    }

    /// Starts `frames` later.
    pub fn delayed(mut self: Box<Self>, frames: u64) -> Box<Self> {
        self.delay = frames;
        self
    }

    /// Leaves out the first `frames`.
    pub fn skipping(mut self: Box<Self>, frames: u64) -> Box<Self> {
        self.skip = frames;
        self
    }

    /// Some passes of its first loop were heard before.
    pub fn after_passes(mut self: Box<Self>, passes: u32) -> Box<Self> {
        if let Some(times) = self.clip.looped.as_mut().and_then(|l| l.times.as_mut()) {
            *times = times.saturating_sub(passes);
        }
        self
    }

    /// Paused from the start.
    pub fn paused(mut self: Box<Self>) -> Box<Self> {
        self.hold = Ramp::hold(0.0);
        self.held = true;
        self
    }

    /// Starts from silence.
    pub fn rising(mut self: Box<Self>, frames: u32) -> Box<Self> {
        self.stop = Ramp::hold(0.0);
        self.stop.retarget(1.0, frames, Curve::Linear);
        self
    }

    /// Continues the level and the fade of another voice.
    pub fn fading(
        mut self: Box<Self>,
        to: f32,
        frames: u32,
        curve: Curve,
        stop: bool,
    ) -> Box<Self> {
        self.level.retarget(to, frames, curve);
        self.then_stop = stop;
        self
    }

    /// Starts lowered by `from`, on its way to `to`.
    pub fn ducked(mut self: Box<Self>, from: f32, to: f32, frames: u32) -> Box<Self> {
        self.duck = Ramp::hold(from);
        if frames > 0 || from != to {
            self.duck.retarget(to, frames, Curve::Linear);
        }
        self
    }

    fn begin_stop(&mut self, frames: u32) {
        // A stop only gets shorter.
        if !self.stopping || frames < self.stop.remaining() {
            self.stop.retarget(0.0, frames, Curve::Linear);
            self.stopping = true;
        }
    }

    /// Writes the next frames of the clip into `out` and returns how many.
    /// Fewer than asked means that it ended or that the file is late.
    fn read(&mut self, out: &mut [f32]) -> usize {
        while self.skip > 0 {
            let block = usize::try_from(self.skip).unwrap_or(usize::MAX);
            let skipped = self.advance(self.until_end(block));
            self.moved(skipped);
            if skipped == 0 {
                return 0;
            }
            self.skip -= skipped as u64;
        }
        let mut done = 0;
        while let Some(rest) = out.get_mut(done * 2..).filter(|rest| rest.len() > 1) {
            let wanted = self.until_end(rest.len() / 2);
            let read = self.read_clip(rest.get_mut(..wanted * 2).unwrap_or_default());
            done += read;
            self.moved(read);
            let played = self.shared.position() + read as u64;
            self.shared.position.store(played, Ordering::Relaxed);
            if read < wanted && !(self.at_end() && self.begin_again()) {
                break;
            }
        }
        done
    }

    /// Goes on from its start, if it was asked to. Nothing is freed here.
    fn begin_again(&mut self) -> bool {
        if !self.repeats || self.stopping || self.spent.is_some() {
            return false;
        }
        let Some(mut again) = self.again.take() else {
            return false;
        };
        std::mem::swap(&mut self.clip, &mut again.clip);
        std::mem::swap(&mut self.shared, &mut again.shared);
        self.spent = Some(again);
        self.repeats = false;
        self.read = 0;
        self.head_at = 0;
        self.leave = None;
        self.loops_left = 0;
        true
    }

    /// `frames`, or those that are left of the pass in progress.
    fn until_end(&self, frames: usize) -> usize {
        let Some(looped) = &self.clip.looped else {
            return frames;
        };
        let left = looped.next_end.saturating_sub(self.read);
        usize::try_from(left).unwrap_or(usize::MAX).min(frames)
    }

    /// Counts frames that were read, and leaves the loop when its time comes.
    fn moved(&mut self, frames: usize) {
        self.read += frames as u64;
        let Some(looped) = &mut self.clip.looped else {
            return;
        };
        if self.read < looped.next_end {
            return;
        }
        looped.next_end += looped.pass.max(1);
        if let Some(times) = &mut looped.times {
            *times = times.saturating_sub(1);
        }
        let asked = self.leave.filter(|(from, _)| self.read >= *from);
        if (asked.is_some() || looped.times == Some(0))
            && let Some(mut looped) = self.clip.looped.take()
        {
            std::mem::swap(&mut self.clip, &mut *looped.after);
            // Another one in the same block: nothing is freed here.
            looped.after.looped = self.old.take();
            self.old = Some(looped);
            self.head_at = 0;
            // The ends of the next loop are from the start of its clip.
            if let Some(next) = &mut self.clip.looped {
                next.next_end = next.next_end.saturating_add(self.read);
            }
            if asked.is_some_and(|(_, all)| !all) {
                self.leave = None;
            }
            if let Some(left) = self.shared.left.get(self.loops_left) {
                left.store(self.read, Ordering::Release);
            }
            self.loops_left += 1;
        }
    }

    fn read_clip(&mut self, out: &mut [f32]) -> usize {
        let head = self.clip.head.get(self.head_at * 2..).unwrap_or_default();
        let from_head = head.len().min(out.len()) / 2;
        for (to, from) in out.iter_mut().zip(head).take(from_head * 2) {
            *to = *from;
        }
        self.head_at += from_head;
        let Some(tail) = &mut self.clip.tail else {
            return from_head;
        };
        let rest = out.get_mut(from_head * 2..).unwrap_or_default();
        let frames = (tail.samples.slots() / 2).min(rest.len() / 2);
        if let Ok(chunk) = tail.samples.read_chunk(frames * 2) {
            for (to, from) in rest.iter_mut().zip(chunk) {
                *to = from;
            }
        }
        from_head + frames
    }

    /// Moves on without a sound, up to `frames`; returns how many.
    fn advance(&mut self, frames: usize) -> usize {
        let in_head = (self.clip.head.len() / 2).saturating_sub(self.head_at);
        if in_head > 0 {
            let moved = in_head.min(frames);
            self.head_at += moved;
            return moved;
        }
        let Some(tail) = &mut self.clip.tail else {
            return 0;
        };
        let moved = (tail.samples.slots() / 2).min(frames);
        if let Ok(chunk) = tail.samples.read_chunk(moved * 2) {
            chunk.commit_all();
        }
        moved
    }

    /// Whether nothing is left to read. `reached` is read before the ring,
    /// so samples written just before the mark are never lost.
    fn at_end(&self) -> bool {
        let head_done = self.head_at * 2 + 1 >= self.clip.head.len();
        let tail_done = self
            .clip
            .tail
            .as_ref()
            .is_none_or(|tail| tail.end.reached() && tail.samples.slots() < 2);
        head_done && tail_done
    }
}

/// What the director asks of the mixer. Times are in frames of the device.
#[derive(Debug)]
pub enum Mix {
    Start(Box<Voice>),
    /// One that waits for the end of another starts now.
    Begin {
        voice: VoiceId,
    },
    Level {
        voice: VoiceId,
        to: f32,
        frames: u32,
        curve: Curve,
        stop: bool,
    },
    /// Over its level, which goes on by itself.
    Duck {
        voice: VoiceId,
        to: f32,
        frames: u32,
    },
    Stop {
        voice: VoiceId,
        frames: u32,
    },
    /// It waits where it is, and its fades with it.
    Pause {
        voice: VoiceId,
        frames: u32,
    },
    Resume {
        voice: VoiceId,
        frames: u32,
    },
    /// In the time of a de-click at least.
    Pan {
        voice: VoiceId,
        pan: Pan,
        frames: u32,
    },
    /// Its loop ends with the first pass that ends at `from` or later, in
    /// frames of the clip.
    Leave {
        voice: VoiceId,
        from: u64,
        /// Also each loop that follows it.
        all: bool,
    },
    /// What it goes on with if it repeats.
    Again {
        voice: VoiceId,
        again: Box<Again>,
    },
    /// At its end it goes on from its start, once, if it has with what.
    Repeat {
        voice: VoiceId,
        on: bool,
    },
    /// It ends with a de-click, and the commands that follow are for another
    /// voice that takes its place.
    Release {
        voice: VoiceId,
    },
    /// Every voice ends in the time of a de-click.
    Silence,
}

/// Memory on its way back, to be freed away from the callback.
#[derive(Debug)]
enum Used {
    Voice(#[allow(dead_code)] Box<Voice>),
    Pan(#[allow(dead_code)] Pan),
    Loop(#[allow(dead_code)] Looped),
    Again(#[allow(dead_code)] Box<Again>),
}

pub struct Mixer {
    /// Boxed, so that a voice comes and goes without a copy on the callback.
    #[allow(clippy::vec_box)]
    voices: Vec<Box<Voice>>,
    commands: Consumer<Mix>,
    used: Producer<Used>,
    scratch: Box<[f32]>,
    declick: u32,
    epoch: Instant,
    peaks: Arc<[AtomicU32]>,
}

/// The side of the mixer that the director keeps.
pub struct MixerHandle {
    commands: Producer<Mix>,
    used: Consumer<Used>,
    peaks: Arc<[AtomicU32]>,
}

impl Mixer {
    /// `epoch` is the origin of the times in [`Shared::started`].
    pub fn new(
        channels: usize,
        max_voices: usize,
        declick_frames: u32,
        epoch: Instant,
    ) -> (Self, MixerHandle) {
        let (commands_in, commands) = RingBuffer::new(QUEUE);
        let (used, used_out) = RingBuffer::new(QUEUE);
        let peaks: Arc<[AtomicU32]> = (0..channels).map(|_| AtomicU32::new(0)).collect();
        let mixer = Self {
            voices: Vec::with_capacity(max_voices.max(1)),
            commands,
            used,
            scratch: vec![0.0; CHUNK * 2].into(),
            declick: declick_frames.max(1),
            epoch,
            peaks: peaks.clone(),
        };
        let handle = MixerHandle {
            commands: commands_in,
            used: used_out,
            peaks,
        };
        (mixer, handle)
    }

    /// Fills `out`, interleaved by `channels`.
    pub fn render(&mut self, out: &mut [f32], channels: usize) {
        self.take_commands();
        out.fill(0.0);
        let channels = channels.max(1);
        for block in out.chunks_mut(CHUNK * channels) {
            let mut waits = false;
            for voice in &mut self.voices {
                waits |= voice.after.is_some();
                mix(
                    voice,
                    block,
                    channels,
                    &mut self.scratch,
                    self.declick,
                    self.epoch,
                );
            }
            if waits {
                self.join(block, channels);
            }
        }
        self.give_back();
        for frame in out.chunks_exact(channels) {
            for (sample, peak) in frame.iter().zip(self.peaks.iter()) {
                // The bits of positive floats keep their order.
                peak.fetch_max(sample.abs().to_bits(), Ordering::Relaxed);
            }
        }
    }

    /// Starts what waits for a voice that ended in this block.
    fn join(&mut self, block: &mut [f32], channels: usize) {
        for index in 0..self.voices.len() {
            let after = self.voices.get(index).and_then(|voice| voice.after);
            let Some(after) = after else { continue };
            let ended = |voice: &Voice| voice.ended_at.filter(|_| voice.id == after);
            let Some(at) = self.voices.iter().find_map(|voice| ended(voice)) else {
                continue;
            };
            if let Some(voice) = self.voices.get_mut(index) {
                voice.after = None;
                voice.delay = at as u64;
                mix(
                    voice,
                    block,
                    channels,
                    &mut self.scratch,
                    self.declick,
                    self.epoch,
                );
            }
        }
    }

    fn take_commands(&mut self) {
        // Each command gives back one thing at most.
        while self.used.slots() > 0 {
            let Ok(command) = self.commands.pop() else {
                return;
            };
            match command {
                Mix::Start(voice) => {
                    if self.voices.len() < self.voices.capacity() {
                        self.voices.push(voice);
                    } else {
                        voice.shared.ended.store(true, Ordering::Release);
                        let _ = self.used.push(Used::Voice(voice));
                    }
                }
                Mix::Begin { voice } => {
                    if let Some(voice) = self.voice(voice) {
                        voice.after = None;
                    }
                }
                Mix::Level {
                    voice,
                    to,
                    frames,
                    curve,
                    stop,
                } => {
                    if let Some(voice) = self.voice(voice) {
                        voice.level.retarget(to, frames, curve);
                        voice.then_stop = stop;
                    }
                }
                Mix::Duck { voice, to, frames } => {
                    let frames = frames.max(self.declick);
                    if let Some(voice) = self.voice(voice) {
                        voice.duck.retarget(to, frames, Curve::Linear);
                    }
                }
                Mix::Stop { voice, frames } => {
                    let frames = frames.max(self.declick);
                    if let Some(voice) = self.voice(voice) {
                        voice.begin_stop(frames);
                    }
                }
                Mix::Pause { voice, frames } => {
                    let frames = frames.max(self.declick);
                    if let Some(voice) = self.voice(voice) {
                        voice.held = true;
                        voice.hold.retarget(0.0, frames, Curve::Linear);
                    }
                }
                Mix::Resume { voice, frames } => {
                    let frames = frames.max(self.declick);
                    if let Some(voice) = self.voice(voice) {
                        voice.held = false;
                        voice.hold.retarget(1.0, frames, Curve::Linear);
                    }
                }
                Mix::Pan { voice, pan, frames } => {
                    let frames = frames.max(self.declick);
                    let old = match self.voice(voice) {
                        Some(voice) => voice.change_pan(pan, frames),
                        None => Some(pan),
                    };
                    if let Some(old) = old {
                        let _ = self.used.push(Used::Pan(old));
                    }
                }
                Mix::Leave { voice, from, all } => {
                    if let Some(voice) = self.voice(voice) {
                        voice.leave = Some((from, all));
                    }
                }
                Mix::Again { voice, again } => {
                    let old = match self.voice(voice) {
                        Some(voice) => voice.again.replace(again),
                        None => Some(again),
                    };
                    if let Some(old) = old {
                        let _ = self.used.push(Used::Again(old));
                    }
                }
                Mix::Repeat { voice, on } => {
                    if let Some(voice) = self.voice(voice) {
                        voice.repeats = on;
                    }
                }
                Mix::Release { voice } => {
                    let frames = self.declick;
                    if let Some(voice) = self.voice(voice) {
                        voice.begin_stop(frames);
                        voice.released = true;
                    }
                }
                Mix::Silence => {
                    for voice in &mut self.voices {
                        voice.begin_stop(self.declick);
                    }
                }
            }
        }
    }

    fn voice(&mut self, id: VoiceId) -> Option<&mut Voice> {
        self.voices
            .iter_mut()
            .find(|voice| voice.id == id && !voice.released)
            .map(|voice| &mut **voice)
    }

    /// Returns the memory of what ended. With the queue full it stays, in
    /// silence, until the next block.
    fn give_back(&mut self) {
        let mut index = 0;
        while let Some(voice) = self.voices.get_mut(index) {
            if self.used.slots() < 4 {
                return;
            }
            if voice.pan_ramp.is_done()
                && let Some(to) = voice.pan_to.take()
            {
                let old = std::mem::replace(&mut voice.pan, to);
                let _ = self.used.push(Used::Pan(old));
            }
            if let Some(old) = voice.old.take() {
                let _ = self.used.push(Used::Loop(old));
            }
            if let Some(spent) = voice.spent.take() {
                let _ = self.used.push(Used::Again(spent));
            }
            if voice.finished {
                let voice = self.voices.swap_remove(index);
                voice.shared.ended.store(true, Ordering::Release);
                let _ = self.used.push(Used::Voice(voice));
            } else {
                index += 1;
            }
        }
    }
}

impl Voice {
    /// Goes to a new pan from the gains of this moment. Returns the memory
    /// that is no longer needed.
    fn change_pan(&mut self, pan: Pan, frames: u32) -> Option<Pan> {
        let t = self.pan_ramp.value();
        if let Some(to) = &self.pan_to {
            for (from, to) in self.pan.iter_mut().zip(to.iter()) {
                *from = between(*from, *to, t);
            }
        }
        self.pan_ramp = Ramp::hold(0.0);
        self.pan_ramp.retarget(1.0, frames, Curve::Linear);
        self.pan_to.replace(pan)
    }
}

fn between(from: [f32; 2], to: [f32; 2], t: f32) -> [f32; 2] {
    let ([from_l, from_r], [to_l, to_r]) = (from, to);
    [from_l + (to_l - from_l) * t, from_r + (to_r - from_r) * t]
}

/// Adds the next frames of a voice to a block of [`CHUNK`] frames at most.
fn mix(
    voice: &mut Voice,
    mut block: &mut [f32],
    channels: usize,
    scratch: &mut [f32],
    declick: u32,
    epoch: Instant,
) {
    // In the block where it ended, or was going to start.
    voice.ended_at = None;
    if voice.after.is_some() {
        voice.finished = voice.stopping;
        return;
    }
    if voice.finished {
        return;
    }
    if voice.held {
        // Not one frame more than those that are heard.
        let left = voice.hold.remaining() as usize;
        if left == 0 {
            voice.finished = voice.stopping;
            return;
        }
        let long = block.len().min(left.saturating_mul(channels));
        block = block.get_mut(..long).unwrap_or_default();
    }
    let mut start = 0;
    if voice.delay > 0 {
        let wait = usize::try_from(voice.delay)
            .unwrap_or(usize::MAX)
            .min(block.len() / channels);
        voice.delay -= wait as u64;
        // Its fade is already under way.
        for _ in 0..wait {
            voice.level.next_gain();
            voice.duck.next_gain();
        }
        start = wait;
        block = block.get_mut(wait * channels..).unwrap_or_default();
        if voice.stopping || block.is_empty() {
            voice.finished = voice.stopping;
            return;
        }
    }
    let frames = block.len() / channels;
    // Read before the samples: see `at_end`.
    let ended = voice.clip.tail.as_ref().is_none_or(|t| t.end.reached());
    let read = voice.read(scratch.get_mut(..frames * 2).unwrap_or_default());
    if read > 0 && voice.shared.started().is_none() {
        let now = u64::try_from(epoch.elapsed().as_nanos()).unwrap_or(u64::MAX);
        voice.shared.started.store(now.max(1), Ordering::Release);
    }

    // The ramps move on even when the file is late: a fade or a stop takes
    // the time that the operator expects.
    let silence = [0.0, 0.0];
    let mut samples = scratch.as_chunks::<2>().0.iter().take(read);
    let mut peaks = [0.0_f32; 2];
    for frame in block.chunks_exact_mut(channels) {
        let [left, right] = *samples.next().unwrap_or(&silence);
        if voice.then_stop && voice.level.is_done() {
            voice.then_stop = false;
            voice.begin_stop(declick);
        }
        let gain = voice.level.next_gain() * voice.duck.next_gain();
        let gain = gain * voice.stop.next_gain() * voice.hold.next_gain();
        let (left, right) = (left * gain, right * gain);
        let [peak_left, peak_right] = peaks;
        peaks = [peak_left.max(left.abs()), peak_right.max(right.abs())];
        match &voice.pan_to {
            None => {
                for (out, [l, r]) in frame.iter_mut().zip(voice.pan.iter()) {
                    *out += left * l + right * r;
                }
            }
            Some(to) => {
                let t = voice.pan_ramp.next_gain();
                for ((out, from), to) in frame.iter_mut().zip(voice.pan.iter()).zip(to.iter()) {
                    let [l, r] = between(*from, *to, t);
                    *out += left * l + right * r;
                }
            }
        }
    }

    for (shared, peak) in voice.shared.peaks.iter().zip(peaks) {
        shared.fetch_max(peak.to_bits(), Ordering::Relaxed);
    }

    let silent = voice.stopping && voice.stop.is_done()
        || voice.then_stop && voice.level.is_done() && voice.level.target() == 0.0;
    // The clip may have changed meanwhile for one that is whole.
    let ended = ended || voice.clip.tail.is_none();
    if silent || read < frames && ended && voice.at_end() {
        voice.finished = true;
        voice.ended_at = (!silent && !voice.stopping).then_some(start + read);
    } else if read < frames {
        voice.shared.starved.fetch_add(1, Ordering::Relaxed);
    }
}

impl MixerHandle {
    /// Gives the command back when the queue is full: the device does not
    /// run.
    pub fn send(&mut self, command: Mix) -> Result<(), Mix> {
        self.commands
            .push(command)
            .map_err(|rtrb::PushError::Full(command)| command)
    }

    /// Frees what the mixer no longer needs.
    pub fn collect(&mut self) {
        while self.used.pop().is_ok() {}
    }

    /// The highest sample of each channel since the last call.
    pub fn take_peaks(&self) -> Vec<f32> {
        self.peaks
            .iter()
            .map(|peak| f32::from_bits(peak.swap(0, Ordering::Relaxed)))
            .collect()
    }
}

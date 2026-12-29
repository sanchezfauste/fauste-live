//! A cue ready to sound: its start in memory and the rest on its way.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use rtrb::{Consumer, Producer, RingBuffer};

/// Interleaved stereo at the rate of the device that plays it.
#[derive(Debug)]
pub struct Clip {
    pub head: Arc<[f32]>,
    /// What follows the head; `None` when the head is the whole file.
    pub tail: Option<Tail>,
    pub looped: Option<Looped>,
    /// What it plays, in the file.
    pub place: Place,
}

/// A clip that goes on for ever, pass after pass, and how it is left. Its
/// ends are in frames of the device from the start of the clip.
#[derive(Debug)]
pub struct Looped {
    /// Where the pass in progress ends.
    pub next_end: u64,
    pub pass: u64,
    /// The passes that are left, if it leaves by itself.
    pub times: Option<u32>,
    /// What follows the loop. Boxed, so that it takes the place of the clip
    /// without a copy or a free on the callback.
    pub after: Box<Clip>,
}

/// Where in its file a clip starts, and where its loop is, in seconds.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Place {
    pub from: f64,
    pub looped: Option<(f64, f64)>,
    /// How many times the loop is heard. `None`: until it is left.
    pub times: Option<u32>,
    /// Where it ends, when it is known.
    pub end: Option<f64>,
}

impl Place {
    /// Where in the file it is after `elapsed` seconds of sound. `left`: when
    /// the loop was left.
    pub fn at(&self, elapsed: f64, left: Option<f64>) -> f64 {
        let Some((from, to)) = self.looped else {
            return self.from + elapsed;
        };
        let first = to - self.from;
        match left {
            Some(left) if elapsed >= left => to + elapsed - left,
            _ if elapsed < first => self.from + elapsed,
            _ => from + (elapsed - first) % (to - from),
        }
    }

    /// How many seconds of sound there are. `left`: when the loop was left.
    /// `None`: nobody knows.
    pub fn length(&self, left: Option<f64>) -> Option<f64> {
        let end = self.end?;
        let Some((from, to)) = self.looped else {
            return Some(end - self.from);
        };
        let passes = || Some(to - self.from + f64::from(self.times?.max(1) - 1) * (to - from));
        Some(left.or_else(passes)? + end - to)
    }

    /// How many passes are over after `elapsed` seconds.
    pub fn passes(&self, elapsed: f64) -> u32 {
        let Some((from, to)) = self.looped else {
            return 0;
        };
        let rest = elapsed - (to - self.from);
        if rest < 0.0 {
            0
        } else {
            1 + (rest / (to - from)) as u32
        }
    }

    /// When the pass that is sounding ends, in seconds of sound.
    pub fn pass_end(&self, elapsed: f64) -> Option<f64> {
        let (from, to) = self.looped?;
        Some(to - self.from + f64::from(self.passes(elapsed)) * (to - from))
    }
}

/// The reading end of a file that is read ahead of the sound.
#[derive(Debug)]
pub struct Tail {
    pub(crate) samples: Consumer<f32>,
    pub(crate) end: Arc<End>,
}

/// How the reading of a file finished.
#[derive(Debug, Default)]
pub struct End {
    reached: AtomicBool,
    failed: AtomicBool,
}

impl End {
    /// Nothing else will be written.
    pub fn reached(&self) -> bool {
        self.reached.load(Ordering::Acquire)
    }

    /// The file could not be read to its end.
    pub fn failed(&self) -> bool {
        self.failed.load(Ordering::Acquire)
    }

    /// To be called after the last sample is written.
    pub fn reach(&self, failed: bool) {
        self.failed.store(failed, Ordering::Release);
        self.reached.store(true, Ordering::Release);
    }
}

impl Tail {
    /// A ring for `frames` stereo frames: its writing end, its end mark and
    /// the tail itself.
    pub fn new(frames: usize) -> (Producer<f32>, Arc<End>, Self) {
        let (writer, samples) = RingBuffer::new(frames.max(1) * 2);
        let end = Arc::new(End::default());
        let tail = Self {
            samples,
            end: end.clone(),
        };
        (writer, end, tail)
    }
}

impl Clip {
    pub fn whole(samples: Vec<f32>) -> Self {
        Self {
            head: samples.into(),
            tail: None,
            looped: None,
            place: Place::default(),
        }
    }

    /// The memory it takes, in bytes.
    pub fn bytes(&self) -> usize {
        let ring = self
            .tail
            .as_ref()
            .map_or(0, |t| t.samples.buffer().capacity());
        let after = self.looped.as_ref().map_or(0, |l| l.after.bytes());
        (self.head.len() + ring) * size_of::<f32>() + after
    }

    /// Another one over the same memory, for a clip that is whole.
    pub fn share(&self) -> Option<Self> {
        let whole = self.tail.is_none() && self.looped.is_none();
        whole.then(|| Self {
            head: self.head.clone(),
            tail: None,
            looped: None,
            place: self.place,
        })
    }
}

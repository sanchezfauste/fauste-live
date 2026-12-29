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

/// Where in its file a clip starts, and where its loops are, in seconds.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Place {
    pub from: f64,
    /// Those that it goes round, in order.
    pub loops: Vec<Span>,
    /// Where it ends, when it is known.
    pub end: Option<f64>,
}

/// A loop in its file, in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    pub from: f64,
    pub to: f64,
    /// How many times it is heard. `None`: until it is left.
    pub times: Option<u32>,
}

/// Where a clip is after some seconds of sound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moment {
    /// In the file.
    pub secs: f64,
    /// `None`: all its loops are over.
    pub lap: Option<Lap>,
}

/// The loop that sounds, or the next one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lap {
    /// Which one, from 0.
    pub index: usize,
    pub span: Span,
    /// The passes that are over.
    pub passes: u32,
    /// When the pass in progress ends, in seconds of sound.
    pub pass_end: f64,
}

impl Lap {
    /// No other pass comes after this one, by itself.
    pub fn is_last(&self) -> bool {
        self.span
            .times
            .is_some_and(|times| self.passes.saturating_add(1) >= times)
    }
}

/// When a loop was left, in seconds of sound: which one, and when its first
/// pass ended.
pub type Left<'a> = &'a dyn Fn(usize, f64) -> Option<f64>;

impl Span {
    /// When it is over, if its first pass ends at `first_end`.
    fn over(&self, index: usize, first_end: f64, left: Left<'_>) -> Option<f64> {
        let by_itself = || {
            let more = self.times?.max(1) - 1;
            Some(first_end + f64::from(more) * (self.to - self.from))
        };
        left(index, first_end).or_else(by_itself)
    }
}

impl Place {
    /// Where it is after `elapsed` seconds of sound.
    pub fn at(&self, elapsed: f64, left: Left<'_>) -> Moment {
        let (mut since, mut from) = (0.0, self.from);
        for (index, span) in self.loops.iter().enumerate() {
            let first_end = since + span.to - from;
            match span.over(index, first_end, left) {
                Some(over) if elapsed >= over => (since, from) = (over, span.to),
                _ => {
                    let long = span.to - span.from;
                    let rest = elapsed - first_end;
                    let (passes, secs) = if rest < 0.0 {
                        (0, from + elapsed - since)
                    } else {
                        (1 + (rest / long) as u32, span.from + rest % long)
                    };
                    let lap = Lap {
                        index,
                        span: *span,
                        passes,
                        pass_end: first_end + f64::from(passes) * long,
                    };
                    return Moment {
                        secs,
                        lap: Some(lap),
                    };
                }
            }
        }
        Moment {
            secs: from + elapsed - since,
            lap: None,
        }
    }

    /// How many seconds of sound there are. `None`: nobody knows.
    pub fn length(&self, left: Left<'_>) -> Option<f64> {
        let (mut since, mut from) = (0.0, self.from);
        for (index, span) in self.loops.iter().enumerate() {
            since = span.over(index, since + span.to - from, left)?;
            from = span.to;
        }
        Some(since + self.end? - from)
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
            place: self.place.clone(),
        })
    }
}

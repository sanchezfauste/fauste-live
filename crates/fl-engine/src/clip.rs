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
        }
    }

    /// The memory it takes, in bytes.
    pub fn bytes(&self) -> usize {
        let ring = self
            .tail
            .as_ref()
            .map_or(0, |t| t.samples.buffer().capacity());
        (self.head.len() + ring) * size_of::<f32>()
    }

    /// Another one over the same memory, for a clip that is whole.
    pub fn share(&self) -> Option<Self> {
        self.tail.is_none().then(|| Self {
            head: self.head.clone(),
            tail: None,
        })
    }
}

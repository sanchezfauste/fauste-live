//! Turns files into clips, and keeps the rest of the long ones ahead of the
//! sound. Never on the callback.

use std::collections::VecDeque;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use crossbeam_channel::{Receiver, Sender, unbounded};
use fc_decode::FileDecoder;
use fc_decode::priority::{Priority, set_current};
use fc_dsp::resample::{StreamResampler, aligned_preroll};
use rtrb::Producer;

use crate::clip::{Clip, End, Tail};

/// A file to prepare for a device.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub file: PathBuf,
    /// The rate of the device.
    pub rate: u32,
    pub from_secs: f64,
    pub head_secs: u32,
    pub whole_secs: u32,
    pub buffer_secs: u32,
}

/// Names a job in its answer.
pub type Key = u64;

/// Prepares a clip. A file longer than `whole_secs` also gives the feed that
/// must be stepped to keep its tail full. A decoder that panics is an error
/// of its file.
pub fn prepare(job: &Job) -> Result<(Clip, Option<Feed>), String> {
    catch_unwind(AssertUnwindSafe(|| prepare_file(job)))
        .unwrap_or_else(|_| Err(format!("{}: the decoder failed", job.file.display())))
}

/// How long a file says it is, which some do not say.
pub fn length_secs(file: &std::path::Path) -> Result<Option<f64>, String> {
    let look = || FileDecoder::open(file).map(|decoder| decoder.duration_hint_secs());
    catch_unwind(AssertUnwindSafe(look))
        .unwrap_or_else(|_| Err(format!("{}: the decoder failed", file.display())))
}

fn prepare_file(job: &Job) -> Result<(Clip, Option<Feed>), String> {
    let mut source = Source::open(job)?;
    let samples = |secs: u32| secs as usize * job.rate as usize * 2;
    let long = source
        .length_secs
        .is_some_and(|length| length - job.from_secs > f64::from(job.whole_secs));
    let wanted = if long {
        samples(job.head_secs)
    } else {
        samples(job.whole_secs.max(job.head_secs))
    };
    let mut head = Vec::new();
    let mut more = true;
    while more && head.len() <= wanted {
        more = source.next_block(&mut head)?;
    }
    if !more {
        return Ok((Clip::whole(head), None));
    }
    let rest = head.split_off(wanted.min(head.len()));
    let (writer, end, tail) = Tail::new(job.buffer_secs as usize * job.rate as usize);
    let mut feed = Feed {
        source: Box::new(source),
        writer,
        end,
        pending: rest,
        sent: 0,
        ended: false,
    };
    while feed.step() == FeedState::Fed {}
    let clip = Clip {
        head: head.into(),
        tail: Some(tail),
    };
    Ok((clip, Some(feed)))
}

/// Where the samples of a long file come from.
trait Blocks: Send {
    /// Adds the next block to `out`. `false` at the end of the file.
    fn next_block(&mut self, out: &mut Vec<f32>) -> Result<bool, String>;
}

/// A file as stereo at the rate of the device.
struct Source {
    decoder: FileDecoder,
    resampler: Option<StreamResampler>,
    block: Vec<f32>,
    /// Samples to leave out at the start: the warm-up of the resampler.
    drop: usize,
    length_secs: Option<f64>,
}

impl Source {
    fn open(job: &Job) -> Result<Self, String> {
        let mut decoder = FileDecoder::open(&job.file)?;
        let length_secs = decoder.duration_hint_secs();
        let from_rate = decoder.sample_rate();
        let start = (job.from_secs.max(0.0) * f64::from(from_rate)).round() as usize;
        let mut resampler = None;
        let mut drop = 0;
        let mut seek_to = start;
        if from_rate != job.rate {
            let stream = StreamResampler::new(from_rate, job.rate)?;
            if start > 0 {
                let (skip_in, skip_out) =
                    aligned_preroll(from_rate, job.rate, stream.warmup_input_frames());
                if start >= skip_in {
                    seek_to = start - skip_in;
                    drop = skip_out * 2;
                } else {
                    seek_to = 0;
                    let ratio = f64::from(job.rate) / f64::from(from_rate);
                    drop = (start as f64 * ratio).round() as usize * 2;
                }
            }
            resampler = Some(stream);
        }
        if seek_to > 0 {
            decoder.seek(seek_to as f64 / f64::from(from_rate))?;
        }
        Ok(Self {
            decoder,
            resampler,
            block: Vec::new(),
            drop,
            length_secs,
        })
    }
}

impl Blocks for Source {
    fn next_block(&mut self, out: &mut Vec<f32>) -> Result<bool, String> {
        let start = out.len();
        let more = match &mut self.resampler {
            None => self.decoder.next_block(out)?,
            Some(resampler) => {
                self.block.clear();
                let more = self.decoder.next_block(&mut self.block)?;
                resampler.push(&self.block, out)?;
                if !more {
                    resampler.finish(out)?;
                }
                more
            }
        };
        let dropped = self.drop.min(out.len() - start);
        out.drain(start..start + dropped);
        self.drop -= dropped;
        Ok(more)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedState {
    /// It wrote something; there may be room for more.
    Fed,
    /// The buffer is full.
    Full,
    /// The file ended, or nobody listens any more.
    Done,
}

/// The writing end of a long file.
pub struct Feed {
    source: Box<dyn Blocks>,
    writer: Producer<f32>,
    end: Arc<End>,
    pending: Vec<f32>,
    /// Samples of `pending` already written.
    sent: usize,
    ended: bool,
}

impl Feed {
    /// Writes what fits and reads one more block when nothing is left.
    pub fn step(&mut self) -> FeedState {
        if self.writer.is_abandoned() {
            return FeedState::Done;
        }
        if self.sent == self.pending.len() {
            if self.ended {
                self.end.reach(false);
                return FeedState::Done;
            }
            self.pending.clear();
            self.sent = 0;
            let (source, pending) = (&mut self.source, &mut self.pending);
            match catch_unwind(AssertUnwindSafe(|| source.next_block(pending))) {
                Ok(Ok(more)) => self.ended = !more,
                Ok(Err(error)) => return self.fail(&error),
                Err(_) => return self.fail("the decoder failed"),
            }
        }
        let rest = self.pending.get(self.sent..).unwrap_or_default();
        // Whole frames only, so that the sides never swap.
        let room = self.writer.slots().min(rest.len()) / 2 * 2;
        if room == 0 && !rest.is_empty() {
            return FeedState::Full;
        }
        if let Ok(chunk) = self.writer.write_chunk_uninit(room) {
            self.sent += chunk.fill_from_iter(rest.iter().copied());
        }
        FeedState::Fed
    }

    fn fail(&mut self, error: &str) -> FeedState {
        tracing::warn!(error, "a file could not be read to its end");
        self.end.reach(true);
        FeedState::Done
    }
}

/// Prepares files and feeds the long ones, on threads of its own or by hand.
pub struct Readers {
    work: Work,
    finished: Receiver<(Key, Result<Clip, String>)>,
}

enum Work {
    Threads(Preparers),
    ByHand {
        jobs: VecDeque<(Key, Job)>,
        feeds: Vec<Feed>,
        finished: Sender<(Key, Result<Clip, String>)>,
    },
}

/// Threads that prepare clips.
struct Preparers {
    jobs: Sender<(Key, Job)>,
    /// What a new thread needs.
    jobs_in: Receiver<(Key, Job)>,
    finished: Sender<(Key, Result<Clip, String>)>,
    threads: usize,
    /// Jobs that did not finish yet.
    busy: Arc<AtomicUsize>,
}

/// Threads that there are from the start. The last one is always left for the
/// standby cue, so that a disk that hangs on other files does not hold it.
pub(crate) const PREPARERS: usize = 3;
/// With this many files that do not answer, the rest wait too.
const MOST_PREPARERS: usize = 32;
/// How often a feeder looks at its file, which is a second ahead or more.
const FEED_EVERY: Duration = Duration::from_millis(50);

impl Preparers {
    fn add(&mut self) -> std::io::Result<()> {
        let (jobs, finished) = (self.jobs_in.clone(), self.finished.clone());
        let busy = self.busy.clone();
        std::thread::Builder::new()
            .name(format!("fl-preparer-{}", self.threads))
            .spawn(move || {
                set_current(Priority::AboveNormal, "preparer");
                for (key, job) in jobs {
                    let clip = prepare(&job).map(|(clip, feed)| {
                        if let Some(feed) = feed {
                            start(feed);
                        }
                        clip
                    });
                    busy.fetch_sub(1, Ordering::AcqRel);
                    if finished.send((key, clip)).is_err() {
                        return;
                    }
                }
            })?;
        self.threads += 1;
        Ok(())
    }

    fn submit(&mut self, key: Key, job: Job) {
        // The others may be held by a disk that does not answer.
        let busy = self.busy.fetch_add(1, Ordering::AcqRel);
        if busy >= self.threads
            && self.threads < MOST_PREPARERS
            && let Err(error) = self.add()
        {
            tracing::error!(%error, "no thread to prepare a file");
        }
        let _ = self.jobs.send((key, job));
    }
}

impl Readers {
    pub fn spawn() -> std::io::Result<Self> {
        let (jobs, jobs_in) = unbounded();
        let (finished_out, finished) = unbounded();
        let mut preparers = Preparers {
            jobs,
            jobs_in,
            finished: finished_out,
            threads: 0,
            busy: Arc::new(AtomicUsize::new(0)),
        };
        for _ in 0..PREPARERS {
            preparers.add()?;
        }
        Ok(Self {
            work: Work::Threads(preparers),
            finished,
        })
    }

    /// No threads: the caller does the work with [`Self::run`].
    pub fn by_hand() -> Self {
        let (finished_out, finished) = unbounded();
        Self {
            work: Work::ByHand {
                jobs: VecDeque::new(),
                feeds: Vec::new(),
                finished: finished_out,
            },
            finished,
        }
    }

    pub fn submit(&mut self, key: Key, job: Job) {
        match &mut self.work {
            Work::Threads(preparers) => preparers.submit(key, job),
            Work::ByHand { jobs, .. } => jobs.push_back((key, job)),
        }
    }

    /// The clips that are ready since the last call.
    pub fn finished(&self) -> Vec<(Key, Result<Clip, String>)> {
        self.finished.try_iter().collect()
    }

    /// Does all the pending work of [`Self::by_hand`].
    pub fn run(&mut self) {
        let Work::ByHand {
            jobs,
            feeds,
            finished,
        } = &mut self.work
        else {
            return;
        };
        for (key, job) in jobs.drain(..) {
            let clip = prepare(&job).map(|(clip, feed)| {
                feeds.extend(feed);
                clip
            });
            let _ = finished.send((key, clip));
        }
        feeds.retain_mut(|feed| fill(feed) != FeedState::Done);
    }
}

/// Steps a feed until its buffer is full or it is done.
fn fill(feed: &mut Feed) -> FeedState {
    loop {
        match feed.step() {
            FeedState::Fed => {}
            state => return state,
        }
    }
}

/// Keeps a long file ahead of the sound on a thread of its own, so that a disk
/// that hangs silences only its file.
fn start(feed: Feed) {
    let end = feed.end.clone();
    let work = move || {
        set_current(Priority::AboveNormal, "feeder");
        let mut feed = feed;
        while fill(&mut feed) != FeedState::Done {
            std::thread::sleep(FEED_EVERY);
        }
    };
    let thread = std::thread::Builder::new().name("fl-feeder".to_owned());
    if let Err(error) = thread.spawn(work) {
        tracing::error!(%error, "no thread to read a file");
        end.reach(true);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::time::Instant;

    use super::*;

    /// A disk that never answers.
    struct Hangs(mpsc::Receiver<()>);

    impl Blocks for Hangs {
        fn next_block(&mut self, _: &mut Vec<f32>) -> Result<bool, String> {
            let _ = self.0.recv();
            Ok(false)
        }
    }

    struct Ends;

    impl Blocks for Ends {
        fn next_block(&mut self, out: &mut Vec<f32>) -> Result<bool, String> {
            out.extend([0.5; 8]);
            Ok(false)
        }
    }

    fn feed(source: impl Blocks + 'static) -> (Feed, Tail) {
        let (writer, end, tail) = Tail::new(100);
        let feed = Feed {
            source: Box::new(source),
            writer,
            end,
            pending: Vec::new(),
            sent: 0,
            ended: false,
        };
        (feed, tail)
    }

    #[test]
    fn a_disk_that_hangs_silences_only_its_own_file() {
        let (_never, answer) = mpsc::channel();
        let (hangs, _tail) = feed(Hangs(answer));
        start(hangs);
        let (good, tail) = feed(Ends);
        start(good);
        let limit = Instant::now() + Duration::from_secs(5);
        while !tail.end.reached() {
            assert!(Instant::now() < limit, "the other file waits");
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(tail.samples.slots(), 8);
    }
}

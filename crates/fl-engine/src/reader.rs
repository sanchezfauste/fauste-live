//! Turns files into clips, and keeps the rest of the long ones ahead of the
//! sound. Never on the callback.

use std::collections::VecDeque;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use crossbeam_channel::{Receiver, Sender, unbounded};
use fc_decode::MAX_CHANNELS;
use fc_decode::priority::{Priority, set_current};
use fc_dsp::resample::{StreamResampler, aligned_preroll};
use fl_model::{Channels, Part, Point, SHORTEST_LOOP_MS, drawn_gain};
use rtrb::Producer;

use crate::clip::{Clip, End, Looped, Place, Span, Tail};
use crate::sound::Sound;

/// A file to prepare for a device.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub file: PathBuf,
    /// The rate of the device.
    pub rate: u32,
    /// Where to start in the file. `None`: at the start of its part.
    pub from_secs: Option<f64>,
    pub part: Part,
    /// It repeats until it is asked to end (R82): its last loop, or all its
    /// part.
    pub repeats: bool,
    /// Those that it plays of a file with more than two (R50).
    pub channels: Option<Channels>,
    pub head_secs: u32,
    pub whole_secs: u32,
    pub buffer_secs: u32,
}

/// Names a job in its answer.
pub type Key = u64;

/// Prepares a clip. One that does not fit whole in memory also gives the feeds
/// that must be stepped to keep its tails full. A decoder that panics is an
/// error of its file.
pub fn prepare(job: &Job) -> Result<(Clip, Vec<Feed>), String> {
    catch_unwind(AssertUnwindSafe(|| prepare_file(job)))
        .unwrap_or_else(|_| Err(format!("{}: the decoder failed", job.file.display())))
}

/// What a file says of itself. Some do not say it all.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Said {
    pub secs: Option<f64>,
    pub channels: Option<u16>,
}

pub fn look(file: &Path) -> Result<Said, String> {
    let look = || {
        Sound::open(file).map(|decoder| Said {
            secs: decoder.duration_hint_secs(),
            channels: count(&decoder),
        })
    };
    catch_unwind(AssertUnwindSafe(look))
        .unwrap_or_else(|_| Err(format!("{}: the decoder failed", file.display())))
}

fn count(decoder: &Sound) -> Option<u16> {
    // Those after them cannot be heard, so they are not there to choose.
    u16::try_from(decoder.channels().min(MAX_CHANNELS))
        .ok()
        .filter(|count| *count > 0)
}

/// Opens a file to play these channels of it.
pub fn open(file: &Path, channels: Option<&Channels>) -> Result<Sound, String> {
    let mut decoder = Sound::open(file)?;
    if let Some(chosen) = channels.and_then(|chosen| chosen.valid(count(&decoder))) {
        let places =
            |side: &[u16]| -> Vec<usize> { side.iter().copied().map(usize::from).collect() };
        decoder.choose_channels(&places(&chosen.left), &places(&chosen.right));
    }
    Ok(decoder)
}

fn prepare_file(job: &Job) -> Result<(Clip, Vec<Feed>), String> {
    let source = Source::open(&job.file, job.channels.as_ref(), job.rate)?;
    let length = source.length_secs;
    let length_ms = length.map(|secs| (secs * 1000.0).ceil() as u32);
    let part = job.part.valid(length_ms);
    let from = job.from_secs.unwrap_or(secs(part.from_ms)).max(0.0);
    // In seconds, because the end of a file is seldom a whole millisecond.
    let mut loops: VecDeque<(f64, f64, Option<u32>)> = part
        .loops
        .iter()
        .map(|looped| (secs(looped.from_ms), secs(looped.to_ms), looped.times))
        .collect();
    if job.repeats {
        if loops.is_empty() {
            let end = match part.to_ms.map(secs).or(length) {
                Some(end) => end,
                None => measure(job)?,
            };
            let start = secs(part.from_ms);
            let shortest = secs(SHORTEST_LOOP_MS);
            loops.extend((end - start >= shortest).then_some((start, end, None)));
        }
        if let Some((_, _, times)) = loops.back_mut() {
            *times = None;
        }
    }
    // Those before the moment where it starts are over (R40).
    while loops.front().is_some_and(|(_, to, _)| from >= *to) {
        loops.pop_front();
    }
    let Some((loop_from, loop_to, times)) = loops.pop_front() else {
        return prepare_plain(job, source, &part, from);
    };

    let (start, end) = (frames(loop_from, job.rate), frames(loop_to, job.rate));
    let first = self::frames(from, job.rate);
    let passes = Passes {
        first: Some(Cut::new(source, from, job.rate, &part, length)?.ending(end)),
        file: job.file.clone(),
        channels: job.channels.clone(),
        rate: job.rate,
        points: part.points.clone(),
        from: loop_from,
        end,
        pass: None,
        kept: Vec::new(),
        keeps: loop_to - loop_from <= f64::from(job.whole_secs),
        whole: false,
        at: 0,
    };
    let (mut clip, mut feeds) = into_clip(job, passes, job.head_secs)?;
    let mut rest = job.clone();
    // What follows may have a loop too (R147).
    rest.part = part;
    rest.part
        .loops
        .retain(|looped| secs(looped.from_ms) >= loop_to);
    rest.repeats = job.repeats && !rest.part.loops.is_empty();
    rest.from_secs = Some(loop_to);
    let (after, more) = prepare_file(&rest)?;
    feeds.extend(more);
    let in_secs = |frames: u64| frames as f64 / f64::from(job.rate);
    clip.place = Place {
        from: in_secs(first),
        loops: std::iter::once(Span {
            from: in_secs(start),
            to: in_secs(end),
            times,
        })
        .chain(after.place.loops.iter().copied())
        .collect(),
        end: after.place.end,
    };
    clip.looped = Some(Looped {
        next_end: end.saturating_sub(first),
        pass: end - start,
        times,
        after: Box::new(after),
    });
    Ok((clip, feeds))
}

/// The length of a file that does not say it, by reading all of it.
fn measure(job: &Job) -> Result<f64, String> {
    let mut source = Source::open(&job.file, job.channels.as_ref(), job.rate)?;
    let (mut block, mut samples) = (Vec::new(), 0);
    loop {
        block.clear();
        let more = source.next_block(&mut block)?;
        samples += block.len();
        if !more {
            return Ok(samples as f64 / 2.0 / f64::from(job.rate));
        }
    }
}

fn prepare_plain(
    job: &Job,
    source: Source,
    part: &Part,
    from: f64,
) -> Result<(Clip, Vec<Feed>), String> {
    let length = source.length_secs;
    let end = part.to_ms.map(secs);
    let mut place = Place {
        from,
        end: end.or(length),
        ..Place::default()
    };
    // Not every decoder can go to the very end.
    if end.or(length).is_some_and(|end| from >= end) {
        let mut clip = Clip::whole(Vec::new());
        clip.place = place;
        return Ok((clip, Vec::new()));
    }
    let left = end.or(length).map(|end| end - from);
    let long = left.is_some_and(|left| left > f64::from(job.whole_secs));
    let head = if long {
        job.head_secs
    } else {
        job.whole_secs.max(job.head_secs)
    };
    let mut cut = Cut::new(source, from, job.rate, part, length)?;
    cut.end = end.map(|end| frames(end, job.rate));
    let (mut clip, feeds) = into_clip(job, cut, head)?;
    if clip.tail.is_none() {
        let read = clip.head.len() as f64 / 2.0 / f64::from(job.rate);
        place.end = Some(from + read);
    }
    clip.place = place;
    Ok((clip, feeds))
}

/// The start in memory, and a feed for the rest if there is any.
fn into_clip(
    job: &Job,
    mut source: impl Blocks + 'static,
    head_secs: u32,
) -> Result<(Clip, Vec<Feed>), String> {
    let wanted = head_secs as usize * job.rate as usize * 2;
    let mut head = Vec::new();
    let mut more = true;
    while more && head.len() <= wanted {
        more = source.next_block(&mut head)?;
    }
    if !more {
        return Ok((Clip::whole(head), Vec::new()));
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
    let mut clip = Clip::whole(head);
    clip.tail = Some(tail);
    Ok((clip, vec![feed]))
}

fn secs(ms: u32) -> f64 {
    f64::from(ms) / 1000.0
}

/// The frame of a device at a moment of the file.
fn frames(secs: f64, rate: u32) -> u64 {
    (secs * f64::from(rate)).round() as u64
}

/// Where the samples of a long file come from.
trait Blocks: Send {
    /// Adds the next block to `out`. `false` at the end of the file.
    fn next_block(&mut self, out: &mut Vec<f32>) -> Result<bool, String>;
}

/// A file as stereo at the rate of the device.
struct Source {
    decoder: Sound,
    rate: u32,
    resampler: Option<StreamResampler>,
    block: Vec<f32>,
    /// Samples to leave out at the start: the warm-up of the resampler.
    drop: usize,
    length_secs: Option<f64>,
}

impl Source {
    fn open(file: &Path, channels: Option<&Channels>, rate: u32) -> Result<Self, String> {
        let decoder = open(file, channels)?;
        let from_rate = decoder.sample_rate();
        let resampler = if from_rate == rate {
            None
        } else {
            Some(StreamResampler::new(from_rate, rate)?)
        };
        Ok(Self {
            length_secs: decoder.duration_hint_secs(),
            decoder,
            resampler,
            rate,
            block: Vec::new(),
            drop: 0,
        })
    }

    /// Goes to a moment before anything is read.
    fn start_at(&mut self, secs: f64) -> Result<(), String> {
        let from_rate = self.decoder.sample_rate();
        let start = (secs.max(0.0) * f64::from(from_rate)).round() as usize;
        let mut seek_to = start;
        if let Some(stream) = self.resampler.as_ref().filter(|_| start > 0) {
            let (skip_in, skip_out) =
                aligned_preroll(from_rate, self.rate, stream.warmup_input_frames());
            if start >= skip_in {
                seek_to = start - skip_in;
                self.drop = skip_out * 2;
            } else {
                seek_to = 0;
                let ratio = f64::from(self.rate) / f64::from(from_rate);
                self.drop = (start as f64 * ratio).round() as usize * 2;
            }
        }
        if seek_to > 0 {
            self.decoder.seek(seek_to as f64 / f64::from(from_rate))?;
        }
        Ok(())
    }
}

/// From a moment of a file to another one, with its fades. Places are in
/// frames of the device from the start of the file.
struct Cut {
    source: Source,
    at: u64,
    end: Option<u64>,
    /// It reaches its end even if the file does not: a pass is always as long.
    exact: bool,
    ended: bool,
    fade_in: (u64, u64),
    fade_out: Option<(u64, u64)>,
    /// The level drawn over it (R143).
    points: Arc<[Point]>,
    rate: u32,
}

/// Silence that is added at a time.
const PAD: u64 = 4096;

impl Cut {
    fn new(
        mut source: Source,
        from: f64,
        rate: u32,
        part: &Part,
        length: Option<f64>,
    ) -> Result<Self, String> {
        source.start_at(from)?;
        let end = part.to_ms.map(secs).or(length);
        let long = |ms: u32| frames(secs(ms), rate);
        let fade_out = end.filter(|_| part.fade_out_ms > 0);
        Ok(Self {
            source,
            at: frames(from, rate),
            end: None,
            exact: false,
            ended: false,
            fade_in: (long(part.from_ms), long(part.fade_in_ms)),
            fade_out: fade_out.map(|end| (frames(end, rate), long(part.fade_out_ms))),
            points: part.points.as_slice().into(),
            rate,
        })
    }

    /// Up to the end of a pass, which has no fade out (R37).
    fn ending(mut self, end: u64) -> Self {
        self.end = Some(end);
        self.exact = true;
        self.fade_out = None;
        self
    }

    fn gain(&self, at: u64) -> f32 {
        let (start, long) = self.fade_in;
        let part = |done: u64, long: u64| (done as f64 / long as f64) as f32;
        let mut gain = 1.0;
        if at < start.saturating_add(long) {
            gain *= part(at.saturating_sub(start), long);
        }
        if let Some((end, long)) = self.fade_out {
            let left = end.saturating_sub(at);
            if left < long {
                gain *= part(left, long);
            }
        }
        if !self.points.is_empty() {
            let ms = at as f64 * 1000.0 / f64::from(self.rate.max(1));
            gain *= drawn_gain(&self.points, ms);
        }
        gain
    }
}

impl Blocks for Cut {
    fn next_block(&mut self, out: &mut Vec<f32>) -> Result<bool, String> {
        let left = self.end.map(|end| end.saturating_sub(self.at));
        if left == Some(0) || self.ended && !self.exact {
            return Ok(false);
        }
        let start = out.len();
        if self.ended {
            let pad = left.unwrap_or(0).min(PAD) as usize;
            out.resize(start + pad * 2, 0.0);
        } else {
            self.ended = !self.source.next_block(out)?;
        }
        if let Some(left) = left {
            let left = usize::try_from(left)
                .unwrap_or(usize::MAX)
                .saturating_mul(2);
            out.truncate(start.saturating_add(left));
        }
        for frame in out.get_mut(start..).unwrap_or_default().chunks_mut(2) {
            let gain = self.gain(self.at);
            if gain < 1.0 {
                frame.iter_mut().for_each(|sample| *sample *= gain);
            }
            self.at += 1;
        }
        Ok(match self.end {
            Some(end) => self.at < end && (self.exact || !self.ended),
            None => !self.ended,
        })
    }
}

/// A loop: what comes before its first end, and then its passes for ever.
struct Passes {
    first: Option<Cut>,
    file: PathBuf,
    channels: Option<Channels>,
    rate: u32,
    /// Those of its part: the level goes by the place in the file (R144).
    points: Vec<Point>,
    /// Where each pass starts, in seconds, and ends, in frames.
    from: f64,
    end: u64,
    pass: Option<Cut>,
    /// A short pass, to read it from the file only once.
    kept: Vec<f32>,
    keeps: bool,
    whole: bool,
    at: usize,
}

impl Blocks for Passes {
    fn next_block(&mut self, out: &mut Vec<f32>) -> Result<bool, String> {
        if let Some(first) = &mut self.first {
            if !first.next_block(out)? {
                self.first = None;
            }
            return Ok(true);
        }
        if self.whole {
            let rest = self.kept.get(self.at..).unwrap_or_default();
            let block = rest.len().min(PAD as usize * 2);
            out.extend(rest.iter().take(block));
            self.at += block;
            if self.at >= self.kept.len() {
                self.at = 0;
            }
            return Ok(true);
        }
        let mut pass = match self.pass.take() {
            Some(pass) => pass,
            None => {
                let source = Source::open(&self.file, self.channels.as_ref(), self.rate)?;
                let part = Part {
                    points: self.points.clone(),
                    ..Part::default()
                };
                Cut::new(source, self.from, self.rate, &part, None)?.ending(self.end)
            }
        };
        let start = out.len();
        let more = pass.next_block(out)?;
        if self.keeps {
            self.kept
                .extend_from_slice(out.get(start..).unwrap_or_default());
        }
        if more {
            self.pass = Some(pass);
        } else {
            self.whole = self.keeps;
        }
        Ok(true)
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
                    let clip = prepare(&job).map(|(clip, feeds)| {
                        feeds.into_iter().for_each(start);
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
            let clip = prepare(&job).map(|(clip, more)| {
                feeds.extend(more);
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

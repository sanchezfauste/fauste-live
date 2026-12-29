//! What each file of the show is like (spec §4.19): one thread of low
//! priority reads them, the most wanted first, and keeps it on disk. The
//! engine knows nothing of it.

use std::collections::HashSet;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use crossbeam_channel::{Receiver, Sender, TryRecvError, unbounded};
use fc_analysis::{Cache, Envelope, Key};
use fc_decode::priority::{Priority, set_current};
use fc_dsp::loudness::{Loudness, LoudnessMeter};
use fl_engine::sound::Sound;
use fl_link::Stamp;
use fl_model::{AnalysisConfig, Channels, CueId};

/// How long a stretch is: finer than an ear or a hand.
const BUCKET_MS: u32 = 5;
/// To be raised when what is kept changes, or how it is found out.
const VERSION: u32 = 1;
/// How often a reading that waits looks whether it may go on.
const LOOK: Duration = Duration::from_millis(50);

/// What a cue plays of a file.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Subject {
    pub file: PathBuf,
    pub channels: Option<Channels>,
    /// Another one when the file changes: it is read again (R78).
    pub stamp: Option<Stamp>,
}

/// The shape of a file, to be drawn.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shape {
    pub secs: f64,
    /// Stretches in a second.
    pub per_sec: f64,
    /// The lowest sample, the highest and the level, from -127 to 127.
    pub peaks: Vec<[i8; 3]>,
    /// From where to where it sounds, in milliseconds (R73). `None`: it is
    /// silent.
    pub sounds: Option<(u32, u32)>,
}

impl Shape {
    fn new(envelope: &Envelope, config: &AnalysisConfig) -> Self {
        let small = |peak: i16| (f32::from(peak) / 32767.0 * 127.0).round() as i8;
        let peaks = envelope.peaks.iter();
        let margin = f64::from(config.margin_ms) / 1000.0;
        let sounds = envelope.audible(-(config.silence_db as f32), margin);
        Self {
            secs: envelope.secs,
            per_sec: 1.0 / envelope.bucket_secs.max(f64::MIN_POSITIVE),
            peaks: peaks
                .map(|peak| [small(peak.min), small(peak.max), small(peak.rms)])
                .collect(),
            sounds: sounds.map(|(from, to)| {
                // Outwards, so that a rounding cuts nothing.
                ((from * 1000.0).floor() as u32, (to * 1000.0).ceil() as u32)
            }),
        }
    }

    /// The extremes and the highest level between two moments.
    pub fn between(&self, from: f64, to: f64) -> [i8; 3] {
        // A rounding must not take it to the stretch before.
        let at = |secs: f64| (secs.max(0.0) * self.per_sec + 1.0e-6) as usize;
        let start = at(from).min(self.peaks.len());
        let end = at(to).max(start + 1).min(self.peaks.len());
        let peaks = self.peaks.get(start..end).unwrap_or_default();
        let join = |[a, b, c]: [i8; 3], [d, e, f]: &[i8; 3]| [a.min(*d), b.max(*e), c.max(*f)];
        peaks.iter().fold([0; 3], join)
    }
}

/// What is wanted now. It takes the place of what was wanted before.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Wanted {
    /// It goes before what is being read.
    pub first: Option<Subject>,
    /// The others, in order.
    pub rest: Vec<Subject>,
    /// Nothing is read for now, because the show sounds (R72). What is on
    /// disk already still comes.
    pub waits: bool,
    pub config: AnalysisConfig,
}

pub type Found = (Subject, Result<Arc<Shape>, String>);

pub struct Shapes {
    wanted: Sender<Wanted>,
    pub found: Receiver<Found>,
}

impl Shapes {
    /// `wake` is called when something is found.
    pub fn spawn(folder: PathBuf, wake: impl Fn() + Send + 'static) -> std::io::Result<Self> {
        let (wanted, inbox) = unbounded();
        let (out, found) = unbounded();
        std::thread::Builder::new()
            .name("fl-shapes".to_owned())
            .spawn(move || {
                set_current(Priority::Low, "analysis");
                let desk = Desk {
                    cache: Cache::new(folder, VERSION),
                    inbox,
                    wanted: Wanted::default(),
                    known: HashSet::new(),
                    swept: false,
                };
                desk.run(&|found| {
                    let is_heard = out.send(found).is_ok();
                    wake();
                    is_heard
                });
            })?;
        Ok(Self { wanted, found })
    }

    pub fn want(&self, wanted: Wanted) {
        if self.wanted.send(wanted).is_err() {
            tracing::error!("the analysis ended");
        }
    }
}

fn sides(subject: &Subject) -> String {
    let channels = subject.channels.as_ref();
    let sides = channels.map(|c| format!("{:?}{:?}", c.left, c.right));
    sides.unwrap_or_default()
}

/// What a cue plays, to be measured (R74).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Measure {
    pub cue: CueId,
    pub subject: Subject,
    pub from_ms: u32,
    /// `None`: to the end of the file.
    pub to_ms: Option<u32>,
}

/// The loudness (LUFS) and the true peak (dBTP). `None`: it is silent, or too
/// short to be measured.
pub type Loud = Option<(f64, f64)>;

fn loud(measured: Option<Loudness>) -> Loud {
    let measured = measured?;
    Some((measured.integrated_lufs?, measured.true_peak_dbtp))
}

fn loudness_key(cache: &Cache, subject: &Subject, from_ms: u32, to_ms: Option<u32>) -> Option<Key> {
    let asked = format!("loudness {} {from_ms} {to_ms:?}", sides(subject));
    cache.key(&subject.file, &asked)
}

/// Measures what a cue plays, or takes it from the disk. `Ok(None)`:
/// `goes_on` said that it is no longer wanted.
pub fn measure(
    folder: PathBuf,
    what: &Measure,
    goes_on: &dyn Fn() -> bool,
) -> Result<Option<Loud>, String> {
    let cache = Cache::new(folder, VERSION);
    let key = loudness_key(&cache, &what.subject, what.from_ms, what.to_ms);
    if let Some(known) = key.as_ref().and_then(|key| cache.load(key)) {
        return Ok(Some(known));
    }
    let read = || read_loudness(what, goes_on);
    let measured = catch_unwind(AssertUnwindSafe(read)).unwrap_or_else(|_| {
        let file = what.subject.file.display();
        Err(format!("{file}: the decoder failed"))
    })?;
    if let (Some(loud), Some(key)) = (&measured, &key)
        && let Err(error) = cache.store(key, loud)
    {
        tracing::warn!(%error, "the loudness is not kept");
    }
    Ok(measured)
}

fn read_loudness(what: &Measure, goes_on: &dyn Fn() -> bool) -> Result<Option<Loud>, String> {
    let subject = &what.subject;
    let mut decoder = fl_engine::reader::open(&subject.file, subject.channels.as_ref())?;
    let rate = decoder.sample_rate().max(1);
    // In samples, two for each frame.
    let place = |ms: u32| usize::try_from(u64::from(ms) * u64::from(rate) / 1000 * 2);
    let from = place(what.from_ms).unwrap_or(usize::MAX);
    let to = what
        .to_ms
        .map_or(usize::MAX, |ms| place(ms).unwrap_or(usize::MAX));
    let mut meter = LoudnessMeter::new(rate);
    let (mut block, mut at, mut more) = (Vec::new(), 0_usize, true);
    while more && at < to {
        if !goes_on() {
            return Ok(None);
        }
        block.clear();
        more = decoder.next_block(&mut block)?;
        let start = from.saturating_sub(at).min(block.len());
        let end = to.saturating_sub(at).min(block.len());
        meter.push(block.get(start..end).unwrap_or_default());
        at = at.saturating_add(block.len());
    }
    Ok(Some(loud(meter.finish())))
}

/// What came of one file.
enum End {
    Found(Result<Envelope, String>),
    /// Something else goes before, or it is no longer wanted.
    Left,
    /// Nobody waits for anything.
    Over,
}

struct Desk {
    cache: Cache,
    inbox: Receiver<Wanted>,
    wanted: Wanted,
    /// What was told already, as it is wanted now.
    known: HashSet<Subject>,
    swept: bool,
}

impl Desk {
    fn run(mut self, tell: &dyn Fn(Found) -> bool) {
        loop {
            let Some(next) = self.next() else {
                let Ok(wanted) = self.inbox.recv() else {
                    return;
                };
                self.take(wanted);
                continue;
            };
            let subject = next.clone();
            let end = match self.kept(&subject) {
                Some(envelope) => End::Found(Ok(envelope)),
                None => self.read(&subject),
            };
            match end {
                End::Found(envelope) => {
                    let config = &self.wanted.config;
                    let shape = envelope.map(|envelope| Arc::new(Shape::new(&envelope, config)));
                    if let Err(error) = &shape {
                        tracing::warn!(file = %subject.file.display(), error, "not analysed");
                    }
                    self.known.insert(subject.clone());
                    if !tell((subject, shape)) {
                        return;
                    }
                }
                End::Left => {}
                End::Over => return,
            }
            // What arrived while it was read from the disk.
            while let Ok(wanted) = self.inbox.try_recv() {
                self.take(wanted);
            }
        }
    }

    fn all(&self) -> impl Iterator<Item = &Subject> {
        self.wanted.first.iter().chain(&self.wanted.rest)
    }

    fn next(&self) -> Option<&Subject> {
        self.all().find(|subject| !self.known.contains(*subject))
    }

    fn take(&mut self, wanted: Wanted) {
        if wanted.config != self.wanted.config {
            self.known.clear();
            self.swept = false;
        }
        self.wanted = wanted;
        if !self.swept {
            self.swept = true;
            let most = u64::from(self.wanted.config.cache_mb) * 1024 * 1024;
            self.cache.sweep(most);
        }
        let mut known = std::mem::take(&mut self.known);
        let all: HashSet<&Subject> = self.all().collect();
        known.retain(|subject| all.contains(subject));
        self.known = known;
    }

    fn key(&self, subject: &Subject) -> Option<Key> {
        self.cache.key(&subject.file, &sides(subject))
    }

    fn kept(&self, subject: &Subject) -> Option<Envelope> {
        self.cache.load(&self.key(subject)?)
    }

    fn read(&mut self, subject: &Subject) -> End {
        // As it was before it was read: one that changes meanwhile has
        // another key, and is read again.
        let key = self.key(subject);
        let read = || self.analyse(subject);
        let end = catch_unwind(AssertUnwindSafe(read)).unwrap_or_else(|_| {
            let file = subject.file.display();
            End::Found(Err(format!("{file}: the decoder failed")))
        });
        if let (End::Found(Ok(envelope)), Some(key)) = (&end, key)
            && self.wanted.config.cache_mb > 0
            && let Err(error) = self.cache.store(&key, envelope)
        {
            tracing::warn!(%error, "the analysis is not kept");
        }
        end
    }

    fn analyse(&mut self, subject: &Subject) -> End {
        let whole = loudness_key(&self.cache, subject, 0, None);
        let sound = fl_engine::reader::open(&subject.file, subject.channels.as_ref());
        let mut decoder = match sound.and_then(Sound::into_decoder) {
            Ok(decoder) => decoder,
            Err(error) => return End::Found(Err(error)),
        };
        let desk = std::cell::RefCell::new((self, false));
        let goes_on = || {
            let (desk, is_over) = &mut *desk.borrow_mut();
            loop {
                match desk.inbox.try_recv() {
                    Ok(wanted) => desk.take(wanted),
                    Err(TryRecvError::Disconnected) => {
                        *is_over = true;
                        return false;
                    }
                    Err(TryRecvError::Empty) if desk.wanted.waits => std::thread::sleep(LOOK),
                    Err(TryRecvError::Empty) => break,
                }
            }
            let mut all = desk.all();
            let first = desk.wanted.first.as_ref();
            let goes_before = |first: &Subject| first != subject && !desk.known.contains(first);
            !first.is_some_and(goes_before) && all.any(|wanted| wanted == subject)
        };
        let analysis = fc_analysis::analyse(&mut decoder, BUCKET_MS, &goes_on);
        let (desk, is_over) = desk.into_inner();
        match analysis {
            Ok(Some(analysis)) => {
                // The same reading measures a cue that plays the whole file.
                if desk.wanted.config.cache_mb > 0
                    && let Some(key) = whole
                {
                    let _ = desk.cache.store(&key, &loud(analysis.loudness));
                }
                End::Found(Ok(analysis.envelope))
            }
            Ok(None) if is_over => End::Over,
            Ok(None) => End::Left,
            Err(error) => End::Found(Err(error)),
        }
    }
}

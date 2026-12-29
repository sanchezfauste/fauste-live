//! Files that are opened away from the thread that draws.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, TryRecvError, bounded};
use fl_model::Fit;
use fl_video::{About, Frame, Frames, Size, probe, still};

use super::{Thing, What};

/// How much a video that is late may wait for its images to come, before it
/// is opened at the right place. Opening takes some tenths of a second.
const LATE: f64 = 1.0;

/// A new place is not looked for more often than this, in seconds.
const AGAIN: f64 = 1.0;

/// How much of the end is read for the last image.
const TAIL: f64 = 0.5;

/// What is seen of a file.
pub enum Images {
    /// The words are drawn each time, at the size of the window.
    Text,
    Picture(Vec<u8>),
    Video(Box<Video>),
}

pub struct Loaded {
    pub size: Size,
    pub images: Images,
}

/// A file that is being opened.
pub struct Loading {
    pub thing: Thing,
    result: Receiver<Result<Loaded, String>>,
    /// It arrived and waits for its turn.
    ready: Option<Loaded>,
}

impl Loading {
    pub fn start(thing: Thing, size: Size, wake: impl Fn() + Send + 'static) -> Self {
        let (out, result) = bounded(1);
        let of = thing.clone();
        let work = move || {
            let loaded = std::panic::catch_unwind(|| load(&of, size));
            let _ = out.send(loaded.unwrap_or_else(|_| Err("it cannot be read".to_owned())));
            wake();
        };
        let thread = std::thread::Builder::new().name("fl-open".to_owned());
        if let Err(error) = thread.spawn(work) {
            tracing::error!(%error, "nothing is opened");
        }
        Self {
            thing,
            result,
            ready: None,
        }
    }

    /// Whether it can be seen at once. `Err`: it never will.
    pub fn look(&mut self) -> Result<bool, String> {
        if self.ready.is_none() {
            match self.result.try_recv() {
                Ok(loaded) => self.ready = Some(loaded?),
                Err(TryRecvError::Empty) => return Ok(false),
                Err(TryRecvError::Disconnected) => return Err("it was not opened".to_owned()),
            }
        }
        match self.ready.as_mut().map(|loaded| &mut loaded.images) {
            Some(Images::Video(video)) => video.has_image(),
            _ => Ok(true),
        }
    }

    pub fn take(self) -> Option<Loaded> {
        self.ready
    }
}

fn load(thing: &Thing, size: Size) -> Result<Loaded, String> {
    let fill = thing.fit == Fit::Fill;
    if thing.text.is_some() {
        let images = Images::Text;
        return Ok(Loaded { size, images });
    }
    let images = match thing.what {
        What::Picture => Images::Picture(still(&thing.file, size, fill)?),
        What::Video(playing) => {
            let about = probe(&thing.file)?;
            Images::Video(Box::new(Video::open(thing, about, playing.secs, size)?))
        }
        What::Last => {
            let about = probe(&thing.file)?;
            let from = (about.secs.unwrap_or(0.0) - TAIL).max(0.0);
            Images::Video(Box::new(Video::open(thing, about, from, size)?))
        }
    };
    Ok(Loaded { size, images })
}

/// A video that is read as it is seen.
pub struct Video {
    file: PathBuf,
    about: About,
    size: Size,
    fill: bool,
    frames: Frames,
    /// The next image, whose time has not come.
    ahead: Option<Frame>,
    /// The time of the last one that was given.
    given: Option<f64>,
    /// The next pass of a loop, open at its start.
    spare: Option<(f64, Frames)>,
    /// When it was last taken to another place.
    moved: Option<Instant>,
}

impl Video {
    fn open(thing: &Thing, about: About, from: f64, size: Size) -> Result<Self, String> {
        let fill = thing.fit == Fit::Fill;
        Ok(Self {
            frames: Frames::open(&thing.file, &about, from, size, fill)?,
            file: thing.file.clone(),
            about,
            size,
            fill,
            ahead: None,
            given: None,
            spare: None,
            moved: None,
        })
    }

    /// `Err`: it has none.
    fn has_image(&mut self) -> Result<bool, String> {
        if self.ahead.is_none() {
            self.ahead = self.frames.take();
        }
        if self.ahead.is_none() && self.frames.is_ended() {
            let why = self.frames.why();
            let why = why.lines().next().filter(|why| !why.is_empty());
            return Err(why.unwrap_or("it has no images there").to_owned());
        }
        Ok(self.ahead.is_some())
    }

    fn frames_from(&self, from: f64) -> Option<Frames> {
        let opened = Frames::open(&self.file, &self.about, from, self.size, self.fill);
        opened
            .inspect_err(|error| tracing::warn!(error, "a video is not opened again"))
            .ok()
    }

    /// Whether the image of where it is has not come yet.
    pub fn is_late(&self) -> bool {
        self.given.is_none() && !self.is_over()
    }

    /// How long until its next image.
    pub fn stays(&self, secs: f64) -> Duration {
        let next = self.ahead.as_ref().map(|frame| {
            let due = self.frames.time_of(frame.place) - 0.5 / self.about.rate;
            Duration::from_secs_f64((due - secs).clamp(0.001, 0.1))
        });
        // It is on its way, or there are no more.
        next.unwrap_or(Duration::from_millis(if self.is_over() { 100 } else { 5 }))
    }

    /// Whether it has nothing else to give.
    pub fn is_over(&self) -> bool {
        self.ahead.is_none() && self.frames.is_ended()
    }

    /// All that is left, up to its last image.
    pub fn last(&mut self) -> Option<Vec<u8>> {
        let mut last = self.ahead.take();
        while let Some(frame) = self.frames.take() {
            last = Some(frame);
        }
        last.map(|frame| frame.pixels)
    }

    /// The image of this moment, when it is another one.
    pub fn at(&mut self, secs: f64, looped: Option<(f64, f64)>, now: Instant) -> Option<Vec<u8>> {
        let image = 1.0 / self.about.rate;
        let moved = self.moved.map(|at| now.saturating_duration_since(at));
        let may_move = moved.is_none_or(|gone| gone.as_secs_f64() > AGAIN);
        if self.given.is_some_and(|given| secs < given - 2.0 * image) {
            let near =
                |(from, _): &mut (f64, Frames)| (*from - image..*from + LATE).contains(&secs);
            let next = match self.spare.take_if(near) {
                Some((_, frames)) => Some(frames),
                None if may_move => {
                    self.moved = Some(now);
                    self.frames_from(secs)
                }
                None => None,
            };
            self.frames = next?;
            self.ahead = None;
            self.given = None;
        }
        match looped {
            Some((from, _)) if self.spare.as_ref().is_none_or(|(at, _)| *at != from) => {
                self.spare = self.frames_from(from).map(|frames| (from, frames));
            }
            Some(_) => {}
            None => self.spare = None,
        }
        let mut found = None;
        while let Some(frame) = self.ahead.take().or_else(|| self.frames.take()) {
            let time = self.frames.time_of(frame.place);
            // The first one after a change of place is better than none.
            if time > secs + image / 2.0 && self.given.is_some() {
                self.ahead = Some(frame);
                break;
            }
            self.given = Some(time);
            found = Some(frame.pixels);
        }
        // It cannot keep up, or it was taken ahead.
        let behind = self.given.is_some_and(|given| secs > given + LATE);
        if behind && self.ahead.is_none() && !self.frames.is_ended() && may_move {
            self.moved = Some(now);
            if let Some(frames) = self.frames_from(secs + 0.2) {
                self.frames = frames;
            }
        }
        found
    }
}

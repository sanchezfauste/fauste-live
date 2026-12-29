//! The engine's side of the projection: it starts the process that projects,
//! tells it what must be on the screen, and starts it again when it falls or
//! hangs (R125). The engine never waits for it.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Sender, TrySendError, bounded, unbounded};
use fl_engine::director::{Playing, State};
use fl_link::{FileInfo, ProjectionStatus, frame};
use fl_model::{Config, Cue, CueId, CueKind, Place, Show};

use crate::launch;
use crate::projector::{Order, Thing, ToProjector, Told, What};

/// How long the first word of a projection may take: it opens a window.
const START: Duration = Duration::from_secs(20);
/// It says something each second. After this long without a word it hangs.
const HANGS: Duration = Duration::from_secs(5);
/// How often `ffmpeg` is looked for.
const LOOK: Duration = Duration::from_secs(5);

/// What a projection says, with the number of its process: one that is ended
/// may still have something in the pipe.
type Answer = (u64, Told);

struct Running {
    child: Child,
    number: u64,
    orders: Sender<ToProjector>,
    /// To take back what the projection has not read.
    waiting: Receiver<ToProjector>,
    place: Place,
    /// When it was last heard.
    heard: Option<Instant>,
    since: Instant,
    last: Option<Order>,
}

impl Drop for Running {
    fn drop(&mut self) {
        if !matches!(self.child.try_wait(), Ok(Some(_))) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

impl Running {
    /// Only the last order matters, so it takes the place of one that waits.
    fn send(&self, message: ToProjector) {
        if let Err(TrySendError::Full(message)) = self.orders.try_send(message) {
            let _ = self.waiting.try_recv();
            let _ = self.orders.try_send(message);
        }
    }
}

pub struct Stage {
    running: Option<Running>,
    number: u64,
    answers: Sender<Answer>,
    pub told: Receiver<Answer>,
    falls: VecDeque<Instant>,
    looked: Option<Instant>,
    status: ProjectionStatus,
    /// The last one that was told to the interface.
    said: ProjectionStatus,
}

impl Stage {
    pub fn new() -> Self {
        let (answers, told) = unbounded();
        Self {
            running: None,
            number: 0,
            answers,
            told,
            falls: VecDeque::new(),
            looked: None,
            status: ProjectionStatus::default(),
            said: ProjectionStatus::default(),
        }
    }

    /// The last one that was told.
    pub fn said(&self) -> &ProjectionStatus {
        &self.said
    }

    /// Whether it changed since the last time.
    pub fn news(&mut self) -> Option<ProjectionStatus> {
        if self.status == self.said {
            return None;
        }
        self.said = self.status.clone();
        Some(self.status.clone())
    }

    /// Takes what a projection says. Returns what the host must do.
    pub fn hear(&mut self, (number, told): Answer) -> Option<Told> {
        let running = self.running.as_mut().filter(|r| r.number == number)?;
        running.heard = Some(Instant::now());
        match told {
            Told::Alive(status) => {
                self.status.lost = status.lost;
                None
            }
            told => Some(told),
        }
    }

    /// The operator chooses a place: what fell or was missing before is
    /// forgotten.
    pub fn forgive(&mut self) {
        self.falls.clear();
        self.status.fallen = false;
        self.status.lost = false;
    }

    /// Keeps the projection there, and tells it what must be seen now.
    pub fn follow(&mut self, state: &State, show: &Show, files: &[FileInfo], config: &Config) {
        let now = Instant::now();
        if self
            .looked
            .is_none_or(|at| now.saturating_duration_since(at) >= LOOK)
        {
            self.looked = Some(now);
            self.status.video = fl_video::find().is_some();
        }
        let place = &config.projection.place;
        self.status.on = *place != Place::None;
        if self.running.as_ref().is_some_and(|r| r.place != *place) {
            self.close();
        }
        if *place == Place::None {
            return;
        }
        if let Some(running) = &mut self.running {
            let ended = !matches!(running.child.try_wait(), Ok(None));
            let (since, most) = running
                .heard
                .map_or((running.since, START), |at| (at, HANGS));
            let hangs = now.saturating_duration_since(since) > most;
            if ended || hangs {
                tracing::error!(ended, hangs, "the projection falls");
                self.running = None;
                self.falls.push_back(now);
            }
        }
        if self.running.is_none() && self.may_start(config, now) {
            match self.start(place.clone()) {
                Ok(running) => self.running = Some(running),
                Err(error) => {
                    tracing::error!(%error, "the projection does not start");
                    self.falls.push_back(now);
                }
            }
        }
        if let Some(running) = &mut self.running {
            let order = order(state, show, files, config);
            if running.last.as_ref() != Some(&order) {
                running.send(ToProjector::Order(Box::new(order.clone())));
                running.last = Some(order);
            }
        }
    }

    fn may_start(&mut self, config: &Config, now: Instant) -> bool {
        let interface = &config.interface;
        let window = Duration::from_secs(interface.restart_window_secs.into());
        self.falls
            .retain(|at| now.saturating_duration_since(*at) < window);
        let may = self.falls.len() <= interface.max_restarts as usize;
        // Once it is given up, only the operator tries again: a window that
        // comes and goes is worse than none.
        self.status.fallen |= !may;
        !self.status.fallen
    }

    fn start(&mut self, place: Place) -> std::io::Result<Running> {
        let mut command = launch::process(&["projection"])?;
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        self.number += 1;
        let number = self.number;
        tracing::info!(pid = child.id(), ?place, "the projection starts");
        let (orders, inbox) = bounded::<ToProjector>(1);
        let waiting = inbox.clone();
        let (input, output) = (child.stdin.take(), child.stdout.take());
        let running = Running {
            child,
            number,
            orders,
            waiting,
            place,
            heard: None,
            since: Instant::now(),
            last: None,
        };
        std::thread::Builder::new()
            .name("fl-orders".to_owned())
            .spawn(move || {
                let Some(mut input) = input else { return };
                for message in inbox {
                    if frame::write(&mut input, &message).is_err() {
                        return;
                    }
                }
            })?;
        let answers = self.answers.clone();
        std::thread::Builder::new()
            .name("fl-projected".to_owned())
            .spawn(move || {
                let Some(mut output) = output else { return };
                while let Ok(told) = frame::read::<Told>(&mut output) {
                    if answers.send((number, told)).is_err() {
                        return;
                    }
                }
            })?;
        Ok(running)
    }

    /// The application ends, or the projection goes to another place.
    pub fn close(&mut self) {
        let Some(mut running) = self.running.take() else {
            return;
        };
        running.send(ToProjector::Close);
        let until = Instant::now() + Duration::from_millis(500);
        while Instant::now() < until && matches!(running.child.try_wait(), Ok(None)) {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

/// All that must be on the screen.
fn order(state: &State, show: &Show, files: &[FileInfo], config: &Config) -> Order {
    let stamp = |cue: CueId| files.iter().find(|of| of.cue == cue)?.stamp;
    let thing = |id: CueId, video: Option<Playing>, last: bool| {
        let cue = show.cue(id)?;
        let (fit, what) = match &cue.kind {
            CueKind::Still(still) => (still.fit, What::Picture),
            CueKind::Audio(audio) => {
                let what = match video {
                    Some(playing) => What::Video(playing),
                    None if last => What::Last,
                    None => What::Video(at_start(cue)?),
                };
                (audio.picture?.fit, what)
            }
            _ => return None,
        };
        let text = match &cue.kind {
            CueKind::Still(still) => still.words().cloned(),
            _ => None,
        };
        // Black has neither.
        let file = match cue.source() {
            Some(file) => file.clone(),
            None if text.is_some() => PathBuf::new(),
            None => return None,
        };
        Some(Thing {
            file,
            text,
            fit,
            stamp: stamp(id),
            what,
        })
    };
    // The picture goes with what is heard, which comes out later.
    let delay = state.outputs.iter().filter_map(|output| output.delay_ms);
    let delay = f64::from(delay.max().unwrap_or(0)) / 1000.0;
    let heard = |playing: Playing| Playing {
        secs: if playing.paused {
            playing.secs
        } else {
            (playing.secs - delay).max(0.0)
        },
        ..playing
    };
    let screen = &state.screen;
    let shown = screen.shown.as_ref();
    Order {
        place: config.projection.place.clone(),
        max_height: config.projection.max_height,
        keys: config.interface.keys.clone(),
        serial: screen.serial,
        fade_ms: screen.fade_ms,
        shown: shown.and_then(|shown| thing(shown.cue, shown.video.map(heard), true)),
        next: screen
            .next
            .iter()
            .filter_map(|id| thing(*id, None, false))
            .collect(),
    }
}

/// Where a video will begin.
fn at_start(cue: &Cue) -> Option<Playing> {
    let CueKind::Audio(audio) = &cue.kind else {
        return None;
    };
    Some(Playing {
        secs: f64::from(audio.part.valid(None).from_ms) / 1000.0,
        paused: true,
        looped: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r124_a_screen_that_is_no_longer_wanted_is_not_missed() {
        let mut stage = Stage::new();
        stage.status.lost = true;
        assert!(stage.news().is_some_and(|status| status.lost));
        stage.forgive();
        assert!(stage.news().is_some_and(|status| !status.lost));
    }
}

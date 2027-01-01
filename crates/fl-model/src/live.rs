//! The show while it runs: GO, the standby cue, the voices and undo.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::chain::{Chains, End, Entry, Link, Round, Step, millis};
use crate::clock::{KeptTimes, NextTime, Settled, Times, Wall};
use crate::{
    Again, AtEnd, AudioCue, Config, Cue, CueId, CueKind, Curve, Duck, Edit, FadeCue, Level,
    Picture, Screen, Send, Show, Shown, StopCue, StopTarget, Then, Waiting,
};

/// A sounding instance of a cue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct VoiceId(pub u64);

/// What can start a sound (R32).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Any cue can be played, and moved to any moment.
    #[default]
    Rehearsal,
    /// Only GO and the panel, and the show is not changed (R51).
    Show,
}

/// What the operator does.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
// An operator gives a few in a second, and none goes through the callback.
#[allow(clippy::large_enum_variant)]
pub enum Command {
    /// `repeat`: the key is held down.
    Go {
        repeat: bool,
    },
    Standby(CueId),
    StandbyNext,
    StandbyPrevious,
    FadeStopAll,
    /// One cue that sounds (R31).
    StopCue(CueId),
    /// Fires a cue and leaves the standby where it is (R33).
    Play(CueId),
    /// Fires a cue of the panel, in both modes (R47, R49).
    Press(CueId),
    /// Takes a cue that sounds to a moment of its file (R34).
    Seek {
        cue: CueId,
        secs: f64,
    },
    SetMode(Mode),
    /// The loop of a cue that sounds ends with the pass in progress (R38).
    LeaveLoop(CueId),
    /// A cue that sounds is heard once more when it reaches its end, or not
    /// (R160).
    Repeat {
        cue: CueId,
        on: bool,
    },
    /// It waits where it is (R88).
    PauseCue(CueId),
    ResumeCue(CueId),
    /// This group in order goes to its next cue (R100).
    NextIn(CueId),
    /// All that sounds and all that waits (R89).
    PauseAll,
    ResumeAll,
    /// The times of the day of a show that was opened in Show (R103).
    AcceptTimes,
    /// The next time of this cue is left out (R104).
    CancelTime(CueId),
    RestoreTime(CueId),
    Panic,
    /// The screen, and nothing else (R119).
    Black,
    Edit(Edit),
    Undo,
    Redo,
}

/// What the engine reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    MediaReady(CueId),
    MediaLoading(CueId),
    MediaBroken(CueId),
    VoiceEnded(VoiceId),
    /// It reached its end and is at its start again (R160).
    Repeated(VoiceId),
    /// What [`Live::crosses`] said is this near its end (R98).
    Crosses {
        voice: VoiceId,
        fade_ms: u32,
    },
}

/// What the engine must do. A cut (`fade_ms: 0`) has a de-click.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Start {
        voice: VoiceId,
        cue: CueId,
        level: Level,
        sends: Vec<Send>,
        /// What another cue lowers it already (R55).
        duck: Level,
    },
    /// Over its level and its fades, which do not change (R56).
    Duck {
        voice: VoiceId,
        to: Level,
        duration_ms: u32,
    },
    /// From the level that it has now into each of these outputs, or from
    /// silence. The others stay as they are (R139).
    Route {
        voice: VoiceId,
        sends: Vec<Send>,
        duration_ms: u32,
        curve: Curve,
    },
    /// From the level the voice has now, in place of a fade in progress.
    Fade {
        voice: VoiceId,
        to: Level,
        duration_ms: u32,
        curve: Curve,
        stop: bool,
    },
    Stop {
        voice: VoiceId,
        fade_ms: u32,
    },
    /// At once and smoothly, in place of a fade in progress.
    SetLevels {
        voice: VoiceId,
        level: Level,
        sends: Vec<Send>,
    },
    /// It goes on from there, with the level and the fades it has.
    Seek {
        voice: VoiceId,
        secs: f64,
    },
    /// The pass in progress is the last one of its loop, and with `all` each
    /// loop that comes after it is heard once (R148, R149).
    LeaveLoop {
        voice: VoiceId,
        all: bool,
    },
    /// At its end it goes on from its start, once, with the level and the
    /// fades that it has (R160).
    Repeat {
        voice: VoiceId,
        on: bool,
    },
    /// It waits where it is, with its fades.
    Pause {
        voice: VoiceId,
        fade_ms: u32,
    },
    Resume {
        voice: VoiceId,
        fade_ms: u32,
    },
    /// This voice will start when `after` ends by itself, with no gap where
    /// the engine can (R86). [`Action::Start`] with the same voice follows.
    Join {
        after: VoiceId,
        voice: VoiceId,
        cue: CueId,
        level: Level,
        sends: Vec<Send>,
        duck: Level,
    },
    /// It will not start.
    Unjoin {
        voice: VoiceId,
    },
    SilenceAll,
    /// The message of this cue is sent (R128).
    Message {
        cue: CueId,
    },
    Notice(Notice),
}

/// What the operator must see.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Notice {
    EndOfList,
    TooSoon,
    Broken(CueId),
    Loading(CueId),
    /// A fade or stop cue whose target does not sound.
    NothingSounding(CueId),
    TooManyVoices(CueId),
    /// The edit was refused: this cue is sounding.
    CueSounding(CueId),
    LastOutput,
    /// The show is not changed in Show (R51).
    Locked,
    /// The time of the day fired it (R101).
    AtItsTime(CueId),
    /// Its time passed and it was not fired (R105).
    Missed(CueId),
    /// A GO right after the time fired the standby cue (R102).
    JustFired(CueId),
}

/// Whether a cue can sound at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Media {
    Loading,
    Ready,
    Broken,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Voice {
    pub id: VoiceId,
    pub cue: CueId,
    /// The level it has, or the one its fade goes to.
    pub level: Level,
    pub sends: Vec<Send>,
    /// What another cue lowers it (R55).
    pub duck: Level,
    /// When a stop in progress ends. A voice with it never comes back.
    pub stops_at: Option<Duration>,
    /// When that stop began.
    pub(crate) stops_from: Duration,
    /// The GO that fired it: one for each.
    pub(crate) chain: u64,
    /// The next GO ends its pass, and does not fire at once (R83).
    pub(crate) holds: bool,
    /// It waits where it is, in silence (R88).
    pub paused: bool,
    /// It is heard once more when it ends (R160).
    pub repeats: bool,
}

impl Voice {
    /// How much of the stop in progress is left, from 1 to 0 (U61).
    pub fn stop_left(&self, now: Duration) -> Option<f32> {
        self.stops_at.map(|end| left_of(self.stops_from, end, now))
    }
}

/// How much is left of what goes from one moment to another, from 1 to 0.
fn left_of(from: Duration, end: Duration, now: Duration) -> f32 {
    let whole = end.saturating_sub(from).as_secs_f32();
    let left = end.saturating_sub(now).as_secs_f32();
    if whole > 0.0 {
        (left / whole).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// A group in order that is going (R100).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Going {
    pub group: CueId,
    /// What it fired last.
    pub cue: Option<CueId>,
    /// Which one it is, from 1.
    pub place: usize,
    pub count: usize,
}

/// The cue that will enter when another one ends (R84).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entering {
    pub after: VoiceId,
    pub cue: CueId,
    /// The voice that waits for it in the engine.
    #[serde(skip)]
    pub(crate) voice: Option<VoiceId>,
}

/// A show that is open.
#[derive(Debug)]
pub struct Live {
    show: Show,
    standby: Option<CueId>,
    /// The cue that a GO asked for and is still loading (R8).
    waiting: Option<CueId>,
    mode: Mode,
    /// The cue that a play asked for and is still loading (R33).
    asked: Option<CueId>,
    /// The last cue that was played or stopped by itself, and when (R33).
    last_press: Option<(CueId, Duration)>,
    media: HashMap<CueId, Media>,
    voices: Vec<Voice>,
    /// What earlier cues left to be done (R41, R42).
    chains: Chains,
    /// How long the voices take to return, by the last one that lowered them.
    duck_up_ms: u32,
    next_voice: u64,
    entering: Option<Entering>,
    /// The voice of what is entering, for the start that is being done.
    reserved: Option<VoiceId>,
    last_go: Option<Duration>,
    screen: Screen,
    times: Times,
    /// Its time fired the standby cue, and until when GO is ignored (R102).
    guard: Option<(CueId, Duration)>,
    /// The chain that its time began last, for each cue.
    by_time: BTreeMap<CueId, u64>,
    /// Its time fires this one now.
    timed: Option<CueId>,
    /// When a **Fade stop all** in progress began, and when it ends (R11).
    stop_all: Option<(Duration, Duration)>,
    undo: VecDeque<Show>,
    redo: Vec<Show>,
    /// The cue whose levels changed last, and when (R16).
    turning: Option<(CueId, Duration)>,
}

impl Live {
    /// Opens a show. Nothing sounds (R14).
    pub fn new(show: Show, standby: Option<CueId>) -> Self {
        let standby = standby
            .filter(|id| show.position(*id).is_some())
            .map_or_else(|| show.first_rest(), |id| show.rest_at(id));
        Self {
            show,
            standby,
            waiting: None,
            mode: Mode::default(),
            asked: None,
            last_press: None,
            media: HashMap::new(),
            voices: Vec::new(),
            chains: Chains::default(),
            duck_up_ms: 0,
            next_voice: 1,
            entering: None,
            reserved: None,
            last_go: None,
            screen: Screen::default(),
            times: Times::default(),
            guard: None,
            by_time: BTreeMap::new(),
            timed: None,
            stop_all: None,
            undo: VecDeque::new(),
            turning: None,
            redo: Vec::new(),
        }
    }

    /// Opens a show again after a failure, with the standby where it was:
    /// `None` is the end of the list. Nothing sounds (R14).
    pub fn resume(show: Show, standby: Option<CueId>) -> Self {
        let mut live = Self::new(show, standby);
        if standby.is_none() {
            live.standby = None;
        }
        live
    }

    /// In the mode that this computer was in (R32).
    pub fn in_mode(mut self, mode: Mode) -> Self {
        self.mode = mode;
        if mode == Mode::Show {
            self.times.wait();
        }
        self
    }

    /// After a failure, with the times that the operator had accepted (R103).
    pub fn with_times(mut self, kept: KeptTimes) -> Self {
        self.times.restore(kept);
        self
    }

    /// After a failure, with the picture that was on the screen (R121).
    pub fn with_still(mut self, cue: Option<CueId>) -> Self {
        let still = |cue: &CueId| self.show.cue(*cue).is_some_and(is_still);
        if let Some(cue) = cue.filter(still) {
            self.screen.show(Shown { cue, voice: None }, 0);
        }
        self
    }

    /// What must be on the screen (R114).
    pub fn screen(&self) -> Screen {
        self.screen
    }

    /// What [`Self::with_still`] needs.
    pub fn still(&self) -> Option<CueId> {
        let shown = self.screen.shown?.cue;
        self.show.cue(shown).is_some_and(is_still).then_some(shown)
    }

    /// What [`Self::with_times`] needs.
    pub fn kept_times(&self) -> KeptTimes {
        self.times.kept()
    }

    /// The times that come: those that were cancelled, and the first that was
    /// not (R104).
    pub fn times(&self) -> Vec<NextTime> {
        self.times.coming(&self.show)
    }

    /// Whether the times of the day wait for the operator (R103).
    pub fn times_wait(&self) -> bool {
        self.times.waits() && self.has_times()
    }

    fn has_times(&self) -> bool {
        self.show.cues.iter().any(|cue| cue.time().is_some())
    }

    /// Whether [`Self::clock`] has to be told the time.
    pub fn follows_clock(&self) -> bool {
        self.mode == Mode::Show && self.has_times()
    }

    /// When the next time of the day comes, if the clock does not jump.
    pub fn next_time(&self) -> Option<Duration> {
        self.times.next()
    }

    /// Fires what the clock says that it is time for (R101). To be called
    /// often.
    pub fn clock(&mut self, wall: Wall, now: Duration, config: &Config) -> Vec<Action> {
        if self.mode != Mode::Show {
            return Vec::new();
        }
        let most = millis(config.clock.late_ms);
        let mut actions = Vec::new();
        for (id, until) in self.times.take_late() {
            actions.extend(self.at_its_time(id, until, now, config));
        }
        for (id, ago) in self.times.follow(wall, now, &self.show) {
            actions.extend(match most.checked_sub(ago) {
                Some(left) => self.at_its_time(id, now + left, now, config),
                None => self.miss(id),
            });
        }
        actions.extend(self.tick(now, config));
        actions
    }

    fn settle(&mut self, id: CueId, how: Settled) {
        if let Some(at) = self.show.cue(id).and_then(Cue::time) {
            self.times.settle(id, at, how);
        }
    }

    /// The operator fired it, alone or in a chain (R106).
    fn fired(&mut self, id: CueId, link: Link) {
        let by_time = self.by_time.get(&id) == Some(&link.chain);
        if !by_time && self.show.cue(id).is_some_and(|cue| cue.at.is_some()) {
            self.times.fired(id);
        }
    }

    fn miss(&mut self, id: CueId) -> Vec<Action> {
        self.settle(id, Settled::Missed);
        vec![Action::Notice(Notice::Missed(id))]
    }

    /// `until`: how long its file is waited for.
    fn at_its_time(
        &mut self,
        id: CueId,
        until: Duration,
        now: Duration,
        config: &Config,
    ) -> Vec<Action> {
        // A GO already asked for it (R106).
        let asked = self.entering.is_some_and(|entering| entering.cue == id);
        if asked || self.waiting == Some(id) {
            self.settle(id, Settled::Fired);
            return Vec::new();
        }
        match self.media(id) {
            _ if self.all_paused() => return self.miss(id),
            Media::Broken => return self.miss(id),
            Media::Loading if now >= until => return self.miss(id),
            Media::Loading => {
                self.times.wait_for(id, until);
                return Vec::new();
            }
            Media::Ready => {}
        }
        self.settle(id, Settled::Fired);
        let mut actions = vec![Action::Notice(Notice::AtItsTime(id))];
        if self.standby == Some(id) {
            // As a GO, which the operator may be about to do (R102).
            self.guard = Some((id, now + millis(config.clock.guard_ms)));
            self.timed = Some(id);
            actions.extend(self.go_to(id, now, config));
            self.timed = None;
            return actions;
        }
        let (fired, next) = self.show.chain(id);
        if self.standby.is_some_and(|standby| fired.contains(&standby)) {
            actions.extend(self.cancel_entry());
            self.waiting = None;
            self.standby = next;
        }
        let wait_ms = self.show.cue(id).map_or(0, |cue| cue.wait_ms);
        let link = self.chains.link(true);
        self.by_time.insert(id, link.chain);
        let waiting = Waiting::new(id, now + millis(wait_ms));
        self.chains.add(link, Step::Wait(waiting));
        actions
    }

    /// Whether something is paused and nothing sounds.
    fn all_paused(&self) -> bool {
        let mut on = self.voices.iter().filter(|voice| voice.stops_at.is_none());
        let paused = self.chains.any(|entry| entry.paused.is_some());
        (paused || on.clone().any(|voice| voice.paused)) && on.all(|voice| voice.paused)
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// The cue that will play from its row once it is loaded.
    pub fn asked(&self) -> Option<CueId> {
        self.asked
    }

    pub fn show(&self) -> &Show {
        &self.show
    }

    pub fn standby(&self) -> Option<CueId> {
        self.standby
    }

    pub fn waiting(&self) -> Option<CueId> {
        self.waiting
    }

    pub fn voices(&self) -> &[Voice] {
        &self.voices
    }

    /// What a GO asked for and enters at the end of a pass (R84).
    pub fn entering(&self) -> Option<Entering> {
        self.entering
    }

    /// How much is left of a **Fade stop all**, from 1 to 0 (U61). While there
    /// is some, another one cuts (R11).
    pub fn stop_all_left(&self, now: Duration) -> Option<f32> {
        let (from, end) = self.stop_all.filter(|(_, end)| now < *end)?;
        (!self.voices.is_empty()).then(|| left_of(from, end, now))
    }

    /// What waits for its moment, the soonest first (R41).
    pub fn timers(&self) -> Vec<Waiting> {
        self.chains.waiting(&self.show)
    }

    /// When there will be something to do, if nothing else happens.
    pub fn next_due(&self) -> Option<Duration> {
        self.chains.next_due()
    }

    /// The cues that what was fired will fire, to have them ready.
    pub fn coming(&self) -> Vec<CueId> {
        // What the groups in order fire next is the nearest.
        let mut coming = Vec::new();
        for round in self.chains.rounds() {
            coming.extend(self.next_items(round, 2));
        }
        coming.extend(self.chains.coming(&self.show));
        coming
    }

    /// The groups in order that are going.
    pub fn going(&self) -> Vec<Going> {
        let rounds = self.chains.rounds().iter();
        let going = rounds.map(|round| Going {
            group: round.cue,
            cue: round.now,
            place: round.next,
            count: round.items.len(),
        });
        going.collect()
    }

    /// The next cues of a group in order that can be fired.
    fn next_items(&self, round: &Round, count: usize) -> Vec<CueId> {
        let again = self
            .goes_again(round)
            .then(|| self.show.fires(round.cue, false));
        let left = round.items.iter().skip(round.next);
        let all = left.chain(again.iter().flatten()).map(|(id, _)| *id);
        let works = |id: &CueId| {
            let is_on = self.show.cue(*id).is_some_and(Cue::rests);
            is_on && self.media_in(*id, true) != Media::Broken
        };
        all.filter(works).take(count).collect()
    }

    /// Whether a group in order begins again after its last cue.
    fn goes_again(&self, round: &Round) -> bool {
        let order = self.show.order(round.cue);
        order.is_some_and(|order| order.times == 0 || round.done + 1 < order.times)
    }

    /// What the end of this voice crosses with, and for how long at most. The
    /// engine knows how long both are, and tells it with [`Event::Crosses`]
    /// (R98).
    pub fn crosses(&self, voice: VoiceId) -> Option<(CueId, u32)> {
        let round = self.chains.round_of(voice)?;
        let of_it = |v: &&Voice| v.id == voice && v.stops_at.is_none() && !v.paused && !v.repeats;
        let cue = self.voices.iter().find(of_it)?.cue;
        self.crossing(round, cue)
    }

    fn crossing(&self, round: &Round, from: CueId) -> Option<(CueId, u32)> {
        let ms = self.show.order(round.cue)?.crossfade_ms;
        let next = self.next_items(round, 1).first().copied()?;
        let cue = self.show.cue(next)?;
        let sounds = cue.file().is_some() && cue.wait_ms == 0;
        // One cue does not sound twice (R9).
        let can = ms > 0 && sounds && next != from && self.media(next) == Media::Ready;
        can.then_some((next, ms))
    }

    /// The files that are needed to fire a cue.
    pub fn needs(&self, id: CueId) -> Vec<CueId> {
        self.needs_in(id, false)
    }

    fn needs_in(&self, id: CueId, in_order: bool) -> Vec<CueId> {
        let is_group = |cue: &Cue| matches!(cue.kind, CueKind::Group(_));
        if !self.show.cue(id).is_some_and(is_group) {
            return vec![id];
        }
        let fires = self.show.fires(id, in_order).into_iter().map(|(id, _)| id);
        if self.show.order(id).is_none() {
            return fires.flat_map(|id| self.needs_in_group(id)).collect();
        }
        // It may be long, and the rest have time.
        let works = |id: &CueId| self.media_in(*id, true) != Media::Broken;
        let first = fires.filter(works).take(2);
        first.flat_map(|id| self.needs_in(id, true)).collect()
    }

    /// Of a cue that a group at once fires: another in order, or one that is
    /// no group.
    fn needs_in_group(&self, id: CueId) -> Vec<CueId> {
        match self.show.order(id) {
            Some(_) => self.needs_in(id, false),
            None => vec![id],
        }
    }

    /// Only audio cues need a file. One is loading until the engine says
    /// otherwise. A group is as its cues are: it waits for all, and one that
    /// is broken does not hold the rest (R43).
    pub fn media(&self, id: CueId) -> Media {
        self.media_in(id, false)
    }

    fn media_in(&self, id: CueId, in_order: bool) -> Media {
        match self.show.cue(id).map(|cue| &cue.kind) {
            Some(CueKind::Audio(_)) => self.media.get(&id).copied().unwrap_or(Media::Loading),
            // It waits for the first one that works (R99).
            Some(CueKind::Group(group)) if group.order.is_some() => {
                let cues = self.show.fires(id, in_order);
                let mut media = cues.iter().map(|(cue, _)| self.media_in(*cue, true));
                let first = media.find(|media| *media != Media::Broken);
                match first {
                    None if cues.is_empty() => Media::Ready,
                    None => Media::Broken,
                    Some(media) => media,
                }
            }
            Some(CueKind::Group(_)) => {
                let cues = self.show.fires(id, in_order);
                let mut media = cues.iter().map(|(cue, _)| self.media(*cue));
                if media.clone().any(|media| media == Media::Loading) {
                    Media::Loading
                } else if !cues.is_empty() && media.all(|media| media == Media::Broken) {
                    Media::Broken
                } else {
                    Media::Ready
                }
            }
            Some(_) => Media::Ready,
            None => Media::Broken,
        }
    }

    /// Does what is due. The engine calls it often.
    pub fn tick(&mut self, now: Duration, config: &Config) -> Vec<Action> {
        let mut actions = Vec::new();
        // It ends: a chain only goes down the list, and what a group fires
        // goes no further.
        loop {
            let mut chains = std::mem::take(&mut self.chains);
            let due = chains.take_due(now, |id| self.media(id) == Media::Loading);
            self.chains = chains;
            let Some(entry) = due else {
                break;
            };
            actions.extend(self.step(entry, now, config));
        }
        actions.extend(self.duck());
        self.follow_screen(now);
        actions
    }

    /// The picture of a video goes with its voice (R117, R118).
    fn follow_screen(&mut self, now: Duration) {
        let Some(shown) = self.screen.shown else {
            return;
        };
        let Some(id) = shown.voice else { return };
        match self.voices.iter().find(|voice| voice.id == id) {
            Some(voice) => {
                if let Some(end) = voice.stops_at {
                    let left = end.saturating_sub(now).as_millis();
                    self.screen.black(u32::try_from(left).unwrap_or(u32::MAX));
                }
            }
            None => {
                let fade_ms = self.picture_of(shown.cue).map_or(0, |p| p.fade_ms);
                self.screen.black(fade_ms);
            }
        }
    }

    fn picture_of(&self, id: CueId) -> Option<Picture> {
        match &self.show.cue(id)?.kind {
            CueKind::Audio(audio) => audio.picture,
            _ => None,
        }
    }

    /// The last image of a video that ends by itself may stay (R117).
    fn keep_image(&mut self, voice: VoiceId) {
        let by_itself = |v: &Voice| v.id == voice && v.stops_at.is_none();
        let ends = self.voices.iter().any(by_itself);
        if let Some(shown) = self.screen.shown
            && shown.voice == Some(voice)
            && ends
            && self
                .picture_of(shown.cue)
                .is_some_and(|p| p.at_end == AtEnd::Stay)
        {
            self.screen.shown = Some(Shown {
                voice: None,
                ..shown
            });
        }
    }

    fn duck_of(&self, id: CueId) -> Option<Duck> {
        match &self.show.cue(id)?.kind {
            CueKind::Audio(audio) => audio.duck,
            _ => None,
        }
    }

    /// The deepest of those that lower the others now (R56).
    fn deepest(&self) -> Option<Duck> {
        self.deepest_without(None)
    }

    fn deepest_without(&self, gone: Option<VoiceId>) -> Option<Duck> {
        let sounds = |v: &&Voice| v.stops_at.is_none() && !v.paused && Some(v.id) != gone;
        let sounding = self.voices.iter().filter(sounds);
        sounding
            .filter_map(|voice| self.duck_of(voice.cue))
            .filter(|duck| duck.level.db() < 0.0)
            .min_by(|a, b| a.level.db().total_cmp(&b.level.db()))
    }

    /// Lowers the voices, or lets them return.
    fn duck(&mut self) -> Vec<Action> {
        let deepest = self.deepest();
        let mut actions = Vec::new();
        let mut voices = std::mem::take(&mut self.voices);
        for voice in voices.iter_mut().filter(|v| v.stops_at.is_none()) {
            let duck = deepest.filter(|_| self.duck_of(voice.cue).is_none());
            let to = duck.map_or(Level::UNITY, |duck| duck.level);
            if to == voice.duck {
                continue;
            }
            let down = duck.filter(|_| to.db() < voice.duck.db());
            voice.duck = to;
            actions.push(Action::Duck {
                voice: voice.id,
                to,
                duration_ms: down.map_or(self.duck_up_ms, |duck| duck.down_ms),
            });
        }
        self.voices = voices;
        if let Some(deepest) = deepest {
            self.duck_up_ms = deepest.up_ms;
        }
        actions
    }

    pub fn apply(&mut self, command: Command, now: Duration, config: &Config) -> Vec<Action> {
        let mut actions = self.command(command, now, config);
        actions.extend(self.tick(now, config));
        actions
    }

    fn command(&mut self, command: Command, now: Duration, config: &Config) -> Vec<Action> {
        match command {
            // A held key counts once (R5).
            Command::Go { repeat: true } => Vec::new(),
            Command::Go { repeat: false } => self.go(now, config),
            Command::Standby(id) => {
                let in_list = self.show.position(id).and_then(|at| self.show.cues.get(at));
                if in_list.is_some_and(|cue| cue.rests()) {
                    return self.set_standby(id);
                }
                Vec::new()
            }
            Command::StandbyNext => {
                if let Some(next) = self.standby.and_then(|id| self.show.next_after(id)) {
                    return self.set_standby(next);
                }
                Vec::new()
            }
            Command::StandbyPrevious => {
                if let Some(cue) = self.show.previous_before(self.standby) {
                    return self.set_standby(cue);
                }
                Vec::new()
            }
            Command::FadeStopAll => self.fade_stop_all(now, config),
            Command::StopCue(id) => self.stop_cue(id, now, config),
            Command::Play(id) => self.play(id, now, config),
            Command::Press(id) => self.press(id, now, config),
            Command::Seek { cue, secs } => self.seek(cue, secs),
            Command::SetMode(mode) => {
                if mode != self.mode {
                    match mode {
                        Mode::Show => self.times.accept(),
                        Mode::Rehearsal => self.times.end(),
                    }
                }
                self.mode = mode;
                if mode == Mode::Show {
                    self.asked = None;
                }
                Vec::new()
            }
            // Nothing enters after it (R87).
            Command::LeaveLoop(id) => self.leave_loop(id),
            Command::Repeat { cue, on } => self.repeat(cue, on),
            Command::PauseCue(id) => self.pause(|voice| voice.cue == id, config),
            Command::ResumeCue(id) => self.resume_voices(|voice| voice.cue == id, config),
            Command::NextIn(id) => self.next_in(id, now, config),
            Command::PauseAll => {
                self.chains.pause(None, now);
                self.pause(|_| true, config)
            }
            Command::ResumeAll => {
                self.chains.resume(now);
                self.resume_voices(|_| true, config)
            }
            Command::AcceptTimes => {
                if self.mode == Mode::Show {
                    self.times.accept();
                }
                Vec::new()
            }
            Command::CancelTime(id) => self.cancel_time(id, true),
            Command::RestoreTime(id) => self.cancel_time(id, false),
            Command::Panic => self.panic(),
            Command::Black => {
                self.screen.black(config.stop.fade_ms);
                Vec::new()
            }
            Command::Edit(_) | Command::Undo | Command::Redo if self.mode == Mode::Show => {
                vec![Action::Notice(Notice::Locked)]
            }
            Command::Edit(edit) => self.edit(edit, now, config),
            Command::Undo => self.undo(),
            Command::Redo => self.redo(),
        }
    }

    pub fn on_event(&mut self, event: Event, now: Duration, config: &Config) -> Vec<Action> {
        let mut actions = self.event(event, now, config);
        actions.extend(self.tick(now, config));
        actions
    }

    fn event(&mut self, event: Event, now: Duration, config: &Config) -> Vec<Action> {
        let (id, media) = match event {
            Event::VoiceEnded(voice) => {
                let paused = self.is_paused(voice);
                self.keep_image(voice);
                self.voices.retain(|v| v.id != voice);
                if let Some(entry) = self.chains.take_voice(voice)
                    && let Step::Until { follow, .. } = entry.step
                {
                    self.chains.ended(entry.link, follow, now);
                    // It ended while it was being paused.
                    if paused {
                        self.chains.pause(Some(entry.link.chain), now);
                    }
                }
                return match self.entering.filter(|e| e.after == voice) {
                    Some(_) if paused => self.cancel_entry(),
                    Some(entering) => self.enter(entering, now, config),
                    None => Vec::new(),
                };
            }
            Event::Repeated(voice) => {
                for voice in self.voices.iter_mut().filter(|v| v.id == voice) {
                    voice.repeats = false;
                }
                return Vec::new();
            }
            Event::Crosses { voice, fade_ms } => {
                return self.cross(voice, fade_ms, now);
            }
            Event::MediaReady(id) => (id, Media::Ready),
            Event::MediaLoading(id) => (id, Media::Loading),
            Event::MediaBroken(id) => (id, Media::Broken),
        };
        if self.show.cue(id).is_none() {
            return Vec::new();
        }
        self.media.insert(id, media);
        let arrived = |id: &CueId| self.media(*id) != Media::Loading;
        let go = self.waiting.filter(arrived);
        let play = self.asked.filter(arrived);
        if go.is_some() {
            self.waiting = None;
        }
        if play.is_some() {
            self.asked = None;
        }
        let mut actions = Vec::new();
        // Asked for in both ways it sounds once.
        for (id, is_go) in go
            .map(|id| (id, true))
            .into_iter()
            .chain(play.filter(|_| play != go).map(|id| (id, false)))
        {
            actions.extend(if self.media(id) == Media::Broken {
                vec![Action::Notice(Notice::Broken(id))]
            } else if is_go {
                self.go_to(id, now, config)
            } else {
                self.alone(id, now, config)
            });
        }
        actions
    }

    /// Does what was left for a moment that has come.
    fn step(&mut self, entry: Entry, now: Duration, config: &Config) -> Vec<Action> {
        let link = entry.link;
        match entry.step {
            Step::Next { after, at } => {
                if let Some(next) = self.show.following(after).and_then(|id| self.show.cue(id)) {
                    let waiting = Waiting::new(next.id, at + millis(next.wait_ms));
                    self.chains.add(link, Step::Wait(waiting));
                }
                Vec::new()
            }
            Step::Turn { at } => self.turn(link, at, now),
            Step::Until { end, follow } => {
                let at = if let End::At(at) = end { at } else { now };
                self.chains.ended(link, follow, at);
                Vec::new()
            }
            Step::Wait(waiting) => {
                let id = waiting.cue;
                // From its moment and not from this one, so that a long chain
                // does not fall behind.
                let at = if waiting.loading { now } else { waiting.at };
                let refused = match self.media(id) {
                    // Its times count (R95).
                    _ if self.is_off(id) => Vec::new(),
                    Media::Loading => {
                        let loading = Waiting {
                            loading: true,
                            ..waiting
                        };
                        self.chains.put_back(Entry {
                            step: Step::Wait(loading),
                            ..entry
                        });
                        return Vec::new();
                    }
                    Media::Broken => vec![Action::Notice(Notice::Broken(id))],
                    Media::Ready => match self.act(id, link, at, now, config) {
                        Ok(actions) => return actions,
                        Err(refused) => refused,
                    },
                };
                // The chain goes on without it (R44).
                self.after(id, link, End::At(at), at);
                refused
            }
        }
    }

    fn is_off(&self, id: CueId) -> bool {
        self.show.cue(id).is_some_and(|cue| cue.off)
    }

    /// Keeps account of what comes after a cue that was done.
    fn after(&mut self, id: CueId, link: Link, end: End, at: Duration) -> Option<u64> {
        let then = self.show.cue(id).map(|cue| cue.then);
        let mut follow = None;
        match then.filter(|_| link.goes_on) {
            Some(Then::Continue { after_ms }) => {
                let at = at + millis(after_ms);
                self.chains.add(link, Step::Next { after: id, at });
            }
            Some(Then::Follow { after_ms }) => follow = Some((id, millis(after_ms))),
            Some(Then::Nothing | Then::AtGo) | None => {}
        }
        // Nobody asks when the others end.
        (follow.is_some() || link.group.is_some())
            .then(|| self.chains.add(link, Step::Until { end, follow }))
    }

    fn set_standby(&mut self, id: CueId) -> Vec<Action> {
        let mut actions = Vec::new();
        if self.standby != Some(id) {
            self.waiting = None;
            actions = self.cancel_entry();
        }
        self.standby = Some(id);
        actions
    }

    /// What was going to enter does not (R85).
    fn cancel_entry(&mut self) -> Vec<Action> {
        let voice = self.entering.take().and_then(|entering| entering.voice);
        let unjoin = voice.map(|voice| Action::Unjoin { voice });
        unjoin.into_iter().collect()
    }

    /// The cue that the next GO will bring to the end of its pass (R83).
    pub fn holding(&self) -> Option<CueId> {
        let voice = self.holds(self.standby)?;
        self.voices.iter().find(|v| v.id == voice).map(|v| v.cue)
    }

    /// The voice that repeats until the GO that fires this cue, or until the
    /// one that has nothing more to fire (R83).
    fn holds(&self, next: Option<CueId>) -> Option<VoiceId> {
        let holds = |voice: &&Voice| {
            let is_on = voice.stops_at.is_none() && !voice.paused;
            voice.holds && is_on && self.show.after_chain(voice.cue) == next
        };
        self.voices.iter().rfind(holds).map(|voice| voice.id)
    }

    /// The pass of a cue that repeats is the last one, and then the standby
    /// enters (R83).
    fn end_pass(&mut self, after: VoiceId, now: Duration, config: &Config) -> Vec<Action> {
        self.last_go = Some(now);
        for voice in self.voices.iter_mut().filter(|voice| voice.id == after) {
            voice.holds = false;
        }
        let mut actions = vec![Action::LeaveLoop {
            voice: after,
            all: true,
        }];
        if let Some(cue) = self.standby {
            let join = self.join(after, cue, config);
            let voice = match &join {
                Some(Action::Join { voice, .. }) => Some(*voice),
                _ => None,
            };
            actions.extend(join);
            self.entering = Some(Entering { after, cue, voice });
        }
        actions
    }

    /// The start of an audio cue without a wait, for the end of a voice.
    fn join(&mut self, after: VoiceId, id: CueId, config: &Config) -> Option<Action> {
        let cue = self.show.cue(id).filter(|cue| cue.wait_ms == 0)?;
        let CueKind::Audio(audio) = &cue.kind else {
            return None;
        };
        let (level, sends) = (audio.level, audio.sends.clone());
        let lowers = audio.duck.is_some();
        if self.voices.len() >= max_voices(config) {
            return None;
        }
        let duck = self.deepest_without(Some(after)).filter(|_| !lowers);
        Some(Action::Join {
            after,
            voice: self.new_voice(),
            cue: id,
            level,
            sends,
            duck: duck.map_or(Level::UNITY, |duck| duck.level),
        })
    }

    fn new_voice(&mut self) -> VoiceId {
        let voice = VoiceId(self.next_voice);
        self.next_voice += 1;
        voice
    }

    /// The cue that repeated has ended.
    fn enter(&mut self, entering: Entering, now: Duration, config: &Config) -> Vec<Action> {
        let id = entering.cue;
        let notice = match self.media(id) {
            Media::Ready => match self.fire(id, now, config) {
                Ok(actions) => return actions,
                Err(refused) => refused,
            },
            Media::Loading => {
                self.waiting = Some(id);
                vec![Action::Notice(Notice::Loading(id))]
            }
            Media::Broken => vec![Action::Notice(Notice::Broken(id))],
        };
        let mut actions = self.cancel_entry();
        actions.extend(notice);
        actions
    }

    /// What a GO does with a standby cue that is ready.
    fn go_to(&mut self, id: CueId, now: Duration, config: &Config) -> Vec<Action> {
        if let Some(entering) = self.entering.filter(|entering| entering.cue == id) {
            return match self.fire(id, now, config) {
                Ok(mut actions) => {
                    let old = |voice: &Voice| voice.id == entering.after;
                    actions.extend(self.stop_voices(old, config.go.early_fade_ms, now));
                    actions
                }
                Err(refused) => refused,
            };
        }
        match self.holds(Some(id)) {
            Some(voice) => self.end_pass(voice, now, config),
            None => self.fire(id, now, config).unwrap_or_else(|refused| refused),
        }
    }

    fn cancel_time(&mut self, id: CueId, cancelled: bool) -> Vec<Action> {
        if let Some(at) = self.show.cue(id).and_then(Cue::time) {
            self.times.cancel(id, at, cancelled);
        }
        Vec::new()
    }

    fn go(&mut self, now: Duration, config: &Config) -> Vec<Action> {
        let interval = Duration::from_millis(config.go.min_interval_ms.into());
        let notice = |notice| vec![Action::Notice(notice)];
        if let Some((cue, _)) = self.guard.filter(|(_, until)| now < *until) {
            return notice(Notice::JustFired(cue));
        }
        if self
            .last_go
            .is_some_and(|last| now.saturating_sub(last) < interval)
        {
            return notice(Notice::TooSoon);
        }
        let Some(id) = self.standby else {
            return match self.holds(None) {
                Some(voice) => self.end_pass(voice, now, config),
                None => notice(Notice::EndOfList),
            };
        };
        match self.media(id) {
            // Both keep the standby, so that an operator who hears nothing
            // and insists never fires the next cue (R7, R8).
            Media::Broken => notice(Notice::Broken(id)),
            Media::Loading => {
                self.waiting = Some(id);
                notice(Notice::Loading(id))
            }
            Media::Ready => self.go_to(id, now, config),
        }
    }

    fn play(&mut self, id: CueId, now: Duration, config: &Config) -> Vec<Action> {
        let interval = Duration::from_millis(config.go.min_interval_ms.into());
        let hurried = self
            .last_press
            .is_some_and(|(cue, last)| cue == id && now.saturating_sub(last) < interval);
        let there = self.show.cue(id).is_some_and(Cue::rests);
        if self.mode == Mode::Show || !there || hurried {
            return Vec::new();
        }
        self.last_press = Some((id, now));
        self.asked = None;
        match self.media(id) {
            Media::Broken => vec![Action::Notice(Notice::Broken(id))],
            Media::Loading => {
                self.asked = Some(id);
                Vec::new()
            }
            Media::Ready => self.alone(id, now, config),
        }
    }

    /// Only what a cue does: no wait before it and nothing after it (R33).
    fn alone(&mut self, id: CueId, now: Duration, config: &Config) -> Vec<Action> {
        let link = self.chains.link(false);
        match self.act(id, link, now, now, config) {
            Ok(actions) => {
                // It is rehearsed with the GO that follows (R87).
                self.hold(id, link);
                actions
            }
            Err(refused) => refused,
        }
    }

    /// The voice of a cue that repeats waits for a GO.
    fn hold(&mut self, id: CueId, link: Link) {
        if self.show.cue(id).is_some_and(Cue::repeats) {
            let own = |voice: &&mut Voice| voice.cue == id && voice.chain == link.chain;
            self.voices
                .iter_mut()
                .filter(own)
                .for_each(|voice| voice.holds = true);
        }
    }

    fn press(&mut self, id: CueId, now: Duration, config: &Config) -> Vec<Action> {
        let button = self.show.button(id).filter(|button| !button.cue.off);
        let Some(button) = button else {
            return Vec::new();
        };
        let (again, wait_ms) = (button.again, button.cue.wait_ms);
        let show = &self.show;
        let targets = self.reaches(id);
        let waits = |entry: &Entry| {
            let next = entry.fires(show);
            next.is_some_and(|next| targets.contains(&next.cue))
        };
        let of_cue = |voice: &Voice| targets.contains(&voice.cue) && voice.stops_at.is_none();
        let goes = self.chains.rounds().iter().any(|round| round.cue == id);
        let is_on = goes || self.voices.iter().any(of_cue) || self.chains.any(waits);
        if again == Again::Stop && is_on {
            let interval = Duration::from_millis(config.go.min_interval_ms.into());
            let hurried = self
                .last_press
                .is_some_and(|(cue, last)| cue == id && now.saturating_sub(last) < interval);
            return if hurried {
                Vec::new()
            } else {
                self.stop_cue(id, now, config)
            };
        }
        if again != Again::Over {
            self.chains.discard(waits);
        }
        self.last_press = Some((id, now));
        // It is done at once by `tick`, unless it has to wait or load.
        let link = self.chains.link(false);
        let waiting = Waiting::new(id, now + millis(wait_ms));
        self.chains.add(link, Step::Wait(waiting));
        Vec::new()
    }

    /// One that is being stopped goes on to its end.
    fn pause(&mut self, reached: impl Fn(&Voice) -> bool, config: &Config) -> Vec<Action> {
        let goes_on = |v: &&mut Voice| v.stops_at.is_none() && !v.paused && reached(v);
        let pause = |voice: &mut Voice| {
            voice.paused = true;
            Action::Pause {
                voice: voice.id,
                fade_ms: config.pause.fade_ms,
            }
        };
        let mut actions: Vec<Action> = self.voices.iter_mut().filter(goes_on).map(pause).collect();
        // It may end while it goes silent, and nothing may sound then.
        if self
            .entering
            .is_some_and(|entering| self.is_paused(entering.after))
        {
            let voice = self
                .entering
                .as_mut()
                .and_then(|entering| entering.voice.take());
            actions.extend(voice.map(|voice| Action::Unjoin { voice }));
        }
        actions
    }

    fn resume_voices(&mut self, reached: impl Fn(&Voice) -> bool, config: &Config) -> Vec<Action> {
        let waits = |v: &&mut Voice| v.stops_at.is_none() && v.paused && reached(v);
        let resume = |voice: &mut Voice| {
            voice.paused = false;
            Action::Resume {
                voice: voice.id,
                fade_ms: config.pause.fade_ms,
            }
        };
        let mut actions: Vec<Action> = self.voices.iter_mut().filter(waits).map(resume).collect();
        let entering = self
            .entering
            .filter(|e| e.voice.is_none() && !self.is_paused(e.after));
        if let Some(mut entering) = entering
            && let Some(join) = self.join(entering.after, entering.cue, config)
        {
            if let Action::Join { voice, .. } = &join {
                entering.voice = Some(*voice);
            }
            self.entering = Some(entering);
            actions.push(join);
        }
        actions
    }

    fn is_paused(&self, voice: VoiceId) -> bool {
        self.voices.iter().any(|v| v.id == voice && v.paused)
    }

    fn seek(&self, id: CueId, secs: f64) -> Vec<Action> {
        if self.mode == Mode::Show || !secs.is_finite() {
            return Vec::new();
        }
        let of_cue = |voice: &&Voice| voice.cue == id && voice.stops_at.is_none();
        let voice = self.voices.iter().rfind(of_cue);
        let seek = |voice: &Voice| Action::Seek {
            voice: voice.id,
            secs: secs.max(0.0),
        };
        voice.map(seek).into_iter().collect()
    }

    /// Fires the standby cue and moves the standby past it and all that it
    /// will fire (R4, R42). `Err`: it could not, and why.
    fn fire(
        &mut self,
        id: CueId,
        now: Duration,
        config: &Config,
    ) -> Result<Vec<Action>, Vec<Action>> {
        let link = self.chains.link(true);
        if self.timed == Some(id) {
            self.by_time.insert(id, link.chain);
        }
        let wait_ms = self.show.cue(id).map_or(0, |cue| cue.wait_ms);
        let actions = if wait_ms > 0 {
            let waiting = Waiting::new(id, now + millis(wait_ms));
            self.chains.add(link, Step::Wait(waiting));
            Vec::new()
        } else {
            let entering = self.entering.filter(|entering| entering.cue == id);
            self.reserved = entering.and_then(|entering| entering.voice);
            let done = self.act(id, link, now, now, config);
            self.reserved = None;
            done?
        };
        self.entering = None;
        self.fired(id, link);
        // From the moment it sounds, also for a cue that had to load: the
        // operator may be insisting right then.
        self.last_go = Some(now);
        self.standby = self.show.after_chain(id);
        Ok(actions)
    }

    /// Does what a cue says. `Err`: it could not, and why. `at`: when it had
    /// to be done, from which what comes after it counts.
    fn act(
        &mut self,
        id: CueId,
        link: Link,
        at: Duration,
        now: Duration,
        config: &Config,
    ) -> Result<Vec<Action>, Vec<Action>> {
        let Some(kind) = self.show.cue(id).map(|cue| cue.kind.clone()) else {
            return Err(Vec::new());
        };
        let (actions, end) = match kind {
            CueKind::Audio(audio) => {
                let (voice, actions) = self
                    .start(id, audio, link, now, config)
                    .ok_or_else(|| vec![Action::Notice(Notice::TooManyVoices(id))])?;
                if link.goes_on {
                    self.hold(id, link);
                }
                (actions, End::Voice(voice))
            }
            // With nothing to fade the chain keeps its time.
            CueKind::Fade(fade) => {
                let end = at + millis(fade.duration_ms);
                (self.fade(id, &fade, link.chain), End::At(end))
            }
            CueKind::Stop(stop) => {
                let end = at + millis(stop.fade_ms);
                (self.stop(id, stop, link.chain, now), End::At(end))
            }
            CueKind::Leave(leave) => {
                let mut left = self.leave_loop(leave.target);
                if left.is_empty() {
                    left.push(Action::Notice(Notice::NothingSounding(id)));
                }
                (left, End::At(at))
            }
            // The standby goes through it, and nothing fires it.
            CueKind::GoTo(_) => (Vec::new(), End::At(at)),
            CueKind::Wait(wait) => (Vec::new(), End::At(at + millis(wait.duration_ms))),
            // Whether it arrives is of no matter to the show (R131).
            CueKind::Message(_) => (vec![Action::Message { cue: id }], End::At(at)),
            CueKind::Still(still) => {
                if !still.is_black() {
                    let shown = Shown {
                        cue: id,
                        voice: None,
                    };
                    self.screen.show(shown, still.fade_ms);
                } else {
                    self.screen.black(still.fade_ms);
                }
                (Vec::new(), End::At(at))
            }
            CueKind::Group(group) => {
                if group.order.is_some() {
                    return Ok(self.in_order(id, link, at, now));
                }
                self.group(id, link, at);
                return Ok(Vec::new());
            }
        };
        self.after(id, link, end, at);
        self.fired(id, link);
        Ok(actions)
    }

    /// Leaves all that a group holds to be done, each with its wait (R43).
    fn group(&mut self, id: CueId, link: Link, at: Duration) {
        let members = self.show.fires(id, link.in_order);
        // One that holds nothing ends at once.
        let end = if members.is_empty() {
            End::At(at)
        } else {
            End::Group
        };
        let group = self.after(id, link, end, at);
        let link = Link {
            group,
            goes_on: false,
            ..link
        };
        for (cue, wait) in members {
            let waiting = Waiting::new(cue, at + wait);
            self.chains.add(link, Step::Wait(waiting));
        }
    }

    /// Begins a group in order. One that is going starts over, as a cue that
    /// sounds does (R9).
    fn in_order(&mut self, id: CueId, link: Link, at: Duration, now: Duration) -> Vec<Action> {
        let over = self.show.button(id).is_some_and(|b| b.again == Again::Over);
        let old = if over {
            Vec::new()
        } else {
            self.take_group(id)
        };
        let actions = self.stop_voices(|voice| old.contains(&voice.id), 0, now);
        let end = End::Group;
        let group = self.after(id, link, end, at);
        let group =
            group.unwrap_or_else(|| self.chains.add(link, Step::Until { end, follow: None }));
        let link = Link {
            group: Some(group),
            goes_on: false,
            in_order: true,
            ..link
        };
        self.chains.begin(group, id, link, at);
        if let Some(round) = self.chains.round(Some(group)) {
            round.items = self.show.fires(id, false);
        }
        self.chains.add(link, Step::Turn { at });
        actions
    }

    /// Takes out the groups in order of a cue, and gives their voices.
    fn take_group(&mut self, id: CueId) -> Vec<VoiceId> {
        let of_cue = self.chains.rounds().iter().filter(|round| round.cue == id);
        let groups: Vec<u64> = of_cue.map(|round| round.group).collect();
        let voices = groups.into_iter();
        voices
            .flat_map(|group| self.chains.take_out(group, true))
            .collect()
    }

    /// A group in order fires its next cue, or ends.
    fn turn(&mut self, link: Link, at: Duration, now: Duration) -> Vec<Action> {
        // After a long stop of the computer it does not go over all that it
        // would have done.
        let at = at.max(now.saturating_sub(Duration::from_secs(1)));
        let Some(mut round) = self.chains.round(link.group).cloned() else {
            return Vec::new();
        };
        let mut actions = Vec::new();
        loop {
            while let Some((id, wait)) = round.items.get(round.next).copied() {
                round.next += 1;
                if !self.show.cue(id).is_some_and(Cue::rests) {
                    continue;
                }
                if self.media_in(id, true) == Media::Broken {
                    actions.push(Action::Notice(Notice::Broken(id)));
                    continue;
                }
                round.now = Some(id);
                self.chains
                    .add(link, Step::Wait(Waiting::new(id, at + wait)));
                if let Some(kept) = self.chains.round(link.group) {
                    *kept = round;
                }
                return actions;
            }
            // One in which nothing lasted would never end (R99).
            if !self.goes_again(&round) || at <= round.since {
                self.chains.finish(round.group, at);
                return actions;
            }
            round.done = round.done.saturating_add(1);
            round.items = self.show.fires(round.cue, false);
            round.next = 0;
            round.since = at;
        }
    }

    /// Its cue in progress ends now (R100).
    fn next_in(&mut self, id: CueId, now: Duration, config: &Config) -> Vec<Action> {
        let Some(round) = self.chains.rounds().iter().rfind(|round| round.cue == id) else {
            return Vec::new();
        };
        let of_it = |v: &&Voice| {
            self.chains
                .round_of(v.id)
                .is_some_and(|r| r.group == round.group)
        };
        let voice = self.voices.iter().find(of_it).filter(|voice| !voice.paused);
        if let Some(voice) = voice
            && let Some((_, fade_ms)) = self.crossing(round, voice.cue)
        {
            return self.cross(voice.id, fade_ms, now);
        }
        let (group, link) = (round.group, round.link);
        let voices = self.chains.take_out(group, false);
        self.chains.add(link, Step::Turn { at: now });
        let fade_ms = config.go.early_fade_ms;
        self.stop_voices(|voice| voices.contains(&voice.id), fade_ms, now)
    }

    /// This voice goes down while the next one of its group rises (R98).
    fn cross(&mut self, voice: VoiceId, fade_ms: u32, now: Duration) -> Vec<Action> {
        if self.crosses(voice).is_none() {
            return Vec::new();
        }
        let Some((group, link)) = self.chains.round_of(voice).map(|r| (r.group, r.link)) else {
            return Vec::new();
        };
        self.chains.take_out(group, false);
        if let Some(round) = self.chains.round(Some(group)) {
            round.rise_ms = Some(fade_ms);
        }
        self.chains.add(link, Step::Turn { at: now });
        for voice in self.voices.iter_mut().filter(|v| v.id == voice) {
            voice.level = Level::OFF;
            voice.stops_at = Some(now + millis(fade_ms));
            voice.stops_from = now;
        }
        vec![Action::Fade {
            voice,
            to: Level::OFF,
            duration_ms: fade_ms,
            curve: Curve::EqualPower,
            stop: true,
        }]
    }

    /// `None` when there is no room for another voice (R9).
    fn start(
        &mut self,
        id: CueId,
        audio: AudioCue,
        link: Link,
        now: Duration,
        config: &Config,
    ) -> Option<(VoiceId, Vec<Action>)> {
        let over = self.show.button(id).is_some_and(|b| b.again == Again::Over);
        let same = |voice: &Voice| voice.cue == id && !over;
        let others = self.voices.iter().filter(|voice| !same(voice)).count();
        // The one that enters has its place already.
        let own = self.reserved;
        let joined = self.entering.and_then(|entering| entering.voice);
        let kept = usize::from(joined.is_some() && own.is_none());
        if others + kept >= max_voices(config) {
            return None;
        }
        let mut actions = Vec::new();
        let gone: Vec<Voice> = self.voices.extract_if(.., |voice| same(voice)).collect();
        for voice in gone {
            // Nothing enters at the end of one that starts again.
            if own.is_none() && self.entering.is_some_and(|e| e.after == voice.id) {
                actions.extend(self.cancel_entry());
            }
            self.chains.discard(|entry| entry.is_of(voice.id));
            // A voice already on a cut needs no other.
            if voice.stops_at.is_none_or(|end| end > now) {
                actions.push(Action::Stop {
                    voice: voice.id,
                    fade_ms: 0,
                });
            }
        }
        let duck = self.deepest().filter(|_| audio.duck.is_none());
        let duck = duck.map_or(Level::UNITY, |duck| duck.level);
        let voice = own.unwrap_or_else(|| self.new_voice());
        self.voices.push(Voice {
            id: voice,
            cue: id,
            level: audio.level,
            sends: audio.sends.clone(),
            duck,
            stops_at: None,
            stops_from: Duration::ZERO,
            chain: link.chain,
            holds: false,
            paused: false,
            repeats: false,
        });
        // After another one of its group (R98).
        let round = self.chains.round(link.group);
        let rise_ms = round.and_then(|round| round.rise_ms.take());
        if let Some(picture) = audio.picture {
            let fade_ms = picture.fade_ms.max(rise_ms.unwrap_or(0));
            let voice = Some(voice);
            self.screen.show(Shown { cue: id, voice }, fade_ms);
        }
        actions.push(Action::Start {
            voice,
            cue: id,
            level: if rise_ms.is_some() {
                Level::OFF
            } else {
                audio.level
            },
            sends: audio.sends,
            duck,
        });
        if let Some(duration_ms) = rise_ms {
            actions.push(Action::Fade {
                voice,
                to: audio.level,
                duration_ms,
                curve: Curve::EqualPower,
                stop: false,
            });
        }
        if let Some(clears) = audio.clears {
            let others = |v: &&Voice| {
                v.chain != link.chain && (clears.panel || self.show.button(v.cue).is_none())
            };
            let others: Vec<VoiceId> = self.voices.iter().filter(others).map(|v| v.id).collect();
            let stopped = self.stop_voices(|v| others.contains(&v.id), clears.fade_ms, now);
            actions.extend(stopped);
        }
        Some((voice, actions))
    }

    fn fade(&mut self, id: CueId, fade: &FadeCue, chain: u64) -> Vec<Action> {
        let mut actions = Vec::new();
        let targets = self.reaches(fade.target);
        // What the group has not fired yet would start after its end (R158).
        let mut reached = fade.stop_target && self.quiet(fade.target);
        if fade.stop_target {
            // Nor does it start after it if it still waits.
            reached |= self.discard_waiting(StopTarget::Cue(fade.target), chain);
            for target in &targets {
                reached |= self.black_of(StopTarget::Cue(*target), fade.duration_ms);
            }
        }
        let target = |voice: &&mut Voice| targets.contains(&voice.cue) && voice.stops_at.is_none();
        for voice in self.voices.iter_mut().filter(target) {
            // In silence there is nothing to hear on its way (R90).
            let duration_ms = if voice.paused { 0 } else { fade.duration_ms };
            if !fade.sends.is_empty() {
                for send in &fade.sends {
                    route(&mut voice.sends, *send);
                }
                actions.push(Action::Route {
                    voice: voice.id,
                    sends: fade.sends.clone(),
                    duration_ms,
                    curve: fade.curve,
                });
            }
            voice.level = fade.level.unwrap_or(voice.level);
            // What only moves between outputs still has its end.
            let is_heard = fade.level.is_some() || fade.stop_target;
            let level = voice.level;
            let voice = voice.id;
            if fade.stop_target {
                self.chains.discard(|entry| entry.is_of(voice));
                if self.screen.shown.is_some_and(|s| s.voice == Some(voice)) {
                    self.screen.black(duration_ms);
                }
            }
            if is_heard {
                actions.push(Action::Fade {
                    voice,
                    to: level,
                    duration_ms,
                    curve: fade.curve,
                    stop: fade.stop_target,
                });
            }
            reached = true;
        }
        if !reached {
            actions.push(Action::Notice(Notice::NothingSounding(id)));
        }
        let ends = |action: &Action| {
            matches!(action, Action::Fade { voice, stop: true, .. }
                if self.entering.is_some_and(|entering| entering.after == *voice))
        };
        if actions.iter().any(ends) {
            actions.extend(self.cancel_entry());
        }
        actions
    }

    /// What waits to fire it is discarded. What the chain of the cue that
    /// stops it will fire is for after it, and stays (R45).
    fn discard_waiting(&mut self, target: StopTarget, chain: u64) -> bool {
        let show = &self.show;
        self.chains.discard(|entry| {
            entry.link.chain != chain
                && match target {
                    StopTarget::Cue(target) => {
                        entry.fires(show).is_some_and(|next| next.cue == target)
                    }
                    StopTarget::All => true,
                }
        })
    }

    fn stop(&mut self, id: CueId, stop: StopCue, chain: u64, now: Duration) -> Vec<Action> {
        let targets = match stop.target {
            StopTarget::Cue(target) => self.reaches(target),
            StopTarget::All => Vec::new(),
        };
        let reached = |voice: &Voice| match stop.target {
            StopTarget::Cue(_) => targets.contains(&voice.cue),
            StopTarget::All => true,
        };
        let quiet = match stop.target {
            StopTarget::Cue(target) => self.quiet(target),
            StopTarget::All => false,
        };
        let waited = self.discard_waiting(stop.target, chain);
        let mut seen = self.black_of(stop.target, stop.fade_ms);
        for target in &targets {
            seen |= self.black_of(StopTarget::Cue(*target), stop.fade_ms);
        }
        if !waited && !quiet && !seen && !self.voices.iter().any(reached) {
            return vec![Action::Notice(Notice::NothingSounding(id))];
        }
        self.stop_voices(reached, stop.fade_ms, now)
    }

    /// Takes a picture away, which has no voice (R118). A video goes with its
    /// own.
    fn black_of(&mut self, target: StopTarget, fade_ms: u32) -> bool {
        let reached = |shown: &Shown| match target {
            StopTarget::Cue(target) => shown.cue == target && shown.voice.is_none(),
            StopTarget::All => true,
        };
        self.screen.shown.as_ref().is_some_and(reached) && self.screen.black(fade_ms)
    }

    /// Stops the voices that `reached` chooses, except those that a stop in
    /// progress ends sooner.
    fn stop_voices(
        &mut self,
        reached: impl Fn(&Voice) -> bool,
        fade_ms: u32,
        now: Duration,
    ) -> Vec<Action> {
        let mut actions = Vec::new();
        for voice in self.voices.iter_mut().filter(|voice| reached(voice)) {
            // One that is paused ends in silence (R90).
            let fade_ms = if voice.paused { 0 } else { fade_ms };
            let end = now + millis(fade_ms);
            if voice.stops_at.is_none_or(|current| end < current) {
                voice.stops_at = Some(end);
                voice.stops_from = now;
                let voice = &*voice;
                // One that is stopped fires nothing (R42).
                self.chains.discard(|entry| entry.is_of(voice.id));
                actions.push(Action::Stop {
                    voice: voice.id,
                    fade_ms,
                });
            }
        }
        // Nothing enters after one that is stopped (R85).
        let stops = |entering: &Entering| {
            let mut voices = self.voices.iter();
            voices.any(|voice| voice.id == entering.after && voice.stops_at.is_some())
        };
        if self.entering.as_ref().is_some_and(stops) {
            actions.extend(self.cancel_entry());
        }
        actions
    }

    fn fade_stop_all(&mut self, now: Duration, config: &Config) -> Vec<Action> {
        self.waiting = None;
        self.asked = None;
        self.times.take_late();
        self.chains.clear();
        self.screen.black(config.stop.fade_ms);
        if self.voices.is_empty() {
            return Vec::new();
        }
        if self.stop_all.is_some_and(|(_, end)| now < end) {
            return self.panic();
        }
        let fade_ms = config.stop.fade_ms;
        self.stop_all = Some((now, now + millis(fade_ms)));
        self.stop_voices(|_| true, fade_ms, now)
    }

    /// What an order on this cue acts on: itself, and all that is under it if
    /// it is a group (R158).
    fn reaches(&self, id: CueId) -> Vec<CueId> {
        let members = self.show.members(id).into_iter().map(|(cue, _)| cue);
        std::iter::once(id).chain(members).collect()
    }

    /// What a group left to be done is not done. Returns whether there was
    /// something. What sounds of it is for the caller.
    fn quiet(&mut self, group: CueId) -> bool {
        let members = self.show.members(group);
        if members.is_empty() {
            return false;
        }
        let rounds = !self.take_group(group).is_empty();
        let show = &self.show;
        let waited = self.chains.discard(|entry| {
            // No chain fires what a group holds, so it is of the group (R43).
            let next = entry.fires(show);
            next.is_some_and(|next| members.iter().any(|(cue, _)| *cue == next.cue))
        });
        rounds || waited
    }

    fn repeat(&mut self, id: CueId, on: bool) -> Vec<Action> {
        // The end of this one is for the cue that enters (R83).
        let ends = self.entering.map(|entering| entering.after);
        let can = |voice: &&mut Voice| {
            let is_on = voice.stops_at.is_none() && !voice.holds;
            voice.cue == id && is_on && Some(voice.id) != ends && voice.repeats != on
        };
        let turn = |voice: &mut Voice| {
            voice.repeats = on;
            Action::Repeat {
                voice: voice.id,
                on,
            }
        };
        self.voices.iter_mut().filter(can).map(turn).collect()
    }

    /// Nothing when the cue does not sound.
    fn leave_loop(&mut self, id: CueId) -> Vec<Action> {
        let targets = self.reaches(id);
        let of_cue = |voice: &&mut Voice| targets.contains(&voice.cue) && voice.stops_at.is_none();
        // With several loops the next GO is still for those that are left.
        let has_more = self.show.cue(id).is_some_and(|cue| match &cue.kind {
            CueKind::Audio(audio) => audio.part.valid(None).loops.len() > 1,
            _ => false,
        });
        let leave = |voice: &mut Voice| {
            voice.holds &= has_more;
            Action::LeaveLoop {
                voice: voice.id,
                all: false,
            }
        };
        self.voices.iter_mut().filter(of_cue).map(leave).collect()
    }

    fn stop_cue(&mut self, id: CueId, now: Duration, config: &Config) -> Vec<Action> {
        self.asked = self.asked.filter(|asked| *asked != id);
        self.times.forget(id);
        let targets = self.reaches(id);
        for target in &targets {
            self.black_of(StopTarget::Cue(*target), config.stop.fade_ms);
        }
        self.last_press = Some((id, now));
        let show = &self.show;
        self.chains.discard(|entry| {
            let next = entry.fires(show);
            next.is_some_and(|next| targets.contains(&next.cue))
        });
        let group = self.take_group(id);
        let reached = |voice: &Voice| targets.contains(&voice.cue) || group.contains(&voice.id);
        let mut of_cue = self.voices.iter().filter(|voice| reached(voice));
        // One that was put over another that stops is not cut with it.
        let again = of_cue.all(|voice| voice.stops_at.is_some());
        let fade_ms = if again { 0 } else { config.stop.fade_ms };
        self.stop_voices(reached, fade_ms, now)
    }

    fn panic(&mut self) -> Vec<Action> {
        self.waiting = None;
        self.asked = None;
        self.times.take_late();
        self.guard = None;
        self.stop_all = None;
        self.entering = None;
        self.chains.clear();
        self.voices.clear();
        self.screen.black(0);
        vec![Action::SilenceAll]
    }

    fn edit(&mut self, edit: Edit, now: Duration, config: &Config) -> Vec<Action> {
        let turned = match &edit {
            Edit::UpdateCue(new) => self.show.cue(new.id).filter(|old| old.only_levels(new)),
            _ => None,
        };
        let turned = turned.map(|cue| cue.id);
        // To undo what came before does not undo it (R157).
        let entered = match &edit {
            Edit::MatchNew(_) => Some(edit.clone()),
            _ => None,
        };
        let mut new = self.show.clone();
        edit.apply(&mut new);
        if new.same_content(&self.show) {
            return Vec::new();
        }
        match self.replace(new) {
            Ok((_, actions)) if entered.is_some() => {
                if let Some(edit) = entered {
                    for show in self.undo.iter_mut().chain(&mut self.redo) {
                        edit.clone().apply(show);
                    }
                }
                actions
            }
            Ok((old, actions)) => {
                let merge = Duration::from_millis(config.edit.merge_ms.into());
                let same_turn = self
                    .turning
                    .is_some_and(|(cue, at)| Some(cue) == turned && now.saturating_sub(at) < merge);
                self.turning = turned.map(|cue| (cue, now));
                if !same_turn {
                    self.undo.push_back(old);
                }
                let levels = usize::try_from(config.edit.undo_levels).unwrap_or(usize::MAX);
                while self.undo.len() > levels {
                    self.undo.pop_front();
                }
                self.redo.clear();
                actions
            }
            Err(notice) => vec![Action::Notice(notice)],
        }
    }

    fn undo(&mut self) -> Vec<Action> {
        self.turning = None;
        let Some(show) = self.undo.back().cloned() else {
            return Vec::new();
        };
        match self.replace(show) {
            Ok((old, actions)) => {
                self.undo.pop_back();
                self.redo.push(old);
                actions
            }
            Err(notice) => vec![Action::Notice(notice)],
        }
    }

    fn redo(&mut self) -> Vec<Action> {
        let Some(show) = self.redo.last().cloned() else {
            return Vec::new();
        };
        match self.replace(show) {
            Ok((old, actions)) => {
                self.redo.pop();
                self.undo.push_back(old);
                actions
            }
            Err(notice) => vec![Action::Notice(notice)],
        }
    }

    /// The one door for every change of the show. It refuses a show in which
    /// a sounding cue is gone or plays another file (R15), and gives back the
    /// old one.
    fn replace(&mut self, mut new: Show) -> Result<(Show, Vec<Action>), Notice> {
        if new.outputs.is_empty() {
            return Err(Notice::LastOutput);
        }
        let file = |show: &Show, id| show.cue(id).and_then(|cue| cue.file().cloned());
        for voice in &self.voices {
            if file(&new, voice.cue) != file(&self.show, voice.cue) {
                return Err(Notice::CueSounding(voice.cue));
            }
        }
        new.keep_ids_of(&self.show);
        let old = std::mem::replace(&mut self.show, new);
        let show = &self.show;
        let is_seen = |shown: Shown| show.cue(shown.cue).is_some_and(Cue::is_seen);
        if !self.screen.shown.is_none_or(is_seen) {
            self.screen.black(0);
        }
        self.chains.discard(
            |entry| matches!(entry.step, Step::Wait(waiting) if show.cue(waiting.cue).is_none()),
        );
        let same_file = |id: CueId| {
            let now = file(&self.show, id);
            now.is_some() && now == file(&old, id)
        };
        self.media.retain(|id, _| same_file(*id));
        let as_it_was = |id: &CueId| {
            let kind = |show: &Show| show.cue(*id).map(|cue| cue.kind.clone());
            same_file(*id) || (file(&old, *id).is_none() && kind(&self.show) == kind(&old))
        };
        let is_on = |id: &CueId| self.show.cue(*id).is_some_and(Cue::rests);
        self.waiting = self.waiting.filter(as_it_was).filter(is_on);
        self.asked = self.asked.filter(as_it_was).filter(is_on);
        self.standby = match self.standby {
            Some(id) => still_there(id, &old, &self.show)
                .map(|now| match (now == id, old.holder(id)) {
                    // It was just put in a group, which GO fires now (R155).
                    (true, None) => self.show.outermost(now),
                    _ => now,
                })
                .and_then(|id| self.show.rest_at(id)),
            None if old.cues.is_empty() => self.show.first_rest(),
            None => None,
        };
        // What was waited for is in a group now: GO fires the group.
        self.waiting = self.waiting.filter(|id| self.standby == Some(*id));
        let mut actions = self.update_voices(&old);
        if let Some(entering) = self.entering {
            if self.standby != Some(entering.cue) {
                actions.extend(self.cancel_entry());
            } else if self.show.cue(entering.cue) != old.cue(entering.cue) {
                // As it is now, when its moment comes.
                let voice = self
                    .entering
                    .as_mut()
                    .and_then(|entering| entering.voice.take());
                actions.extend(voice.map(|voice| Action::Unjoin { voice }));
            }
        }
        Ok((old, actions))
    }

    /// Sends the levels that an edit changed to the voices that sound.
    fn update_voices(&mut self, old: &Show) -> Vec<Action> {
        let audio = |show: &Show, id| match show.cue(id).map(|cue| &cue.kind) {
            Some(CueKind::Audio(audio)) => Some(audio.clone()),
            _ => None,
        };
        let mut actions = Vec::new();
        for voice in self.voices.iter_mut().filter(|v| v.stops_at.is_none()) {
            let (Some(before), Some(after)) = (audio(old, voice.cue), audio(&self.show, voice.cue))
            else {
                continue;
            };
            // Another part of the file is for the next time (R39).
            if before.level == after.level && before.sends == after.sends {
                continue;
            }
            // What only a fade moved stays where it is.
            if before.level != after.level {
                voice.level = after.level;
            }
            let gone = |send: &Send| {
                let has = |sends: &[Send]| sends.iter().any(|one| one.output == send.output);
                has(&before.sends) && !has(&after.sends)
            };
            voice.sends.retain(|send| !gone(send));
            for send in after
                .sends
                .iter()
                .filter(|send| !before.sends.contains(send))
            {
                route(&mut voice.sends, *send);
            }
            actions.push(Action::SetLevels {
                voice: voice.id,
                level: voice.level,
                sends: voice.sends.clone(),
            });
        }
        actions
    }
}

/// Whether it puts a picture that stays by itself.
fn is_still(cue: &Cue) -> bool {
    matches!(&cue.kind, CueKind::Still(still) if !still.is_black())
}

/// Changes one of the outputs of a voice, or adds it.
fn route(sends: &mut Vec<Send>, new: Send) {
    match sends.iter_mut().find(|send| send.output == new.output) {
        Some(send) => *send = new,
        None => sends.push(new),
    }
}

fn max_voices(config: &Config) -> usize {
    usize::try_from(config.engine.max_voices).unwrap_or(usize::MAX)
}

/// The standby after a change: the same cue; when it is gone, the first one
/// that followed it and is left, else the last of the list.
fn still_there(id: CueId, old: &Show, new: &Show) -> Option<CueId> {
    let following = old.cues.iter().skip(old.position(id)?);
    following
        .map(|cue| cue.id)
        .find(|id| new.cue(*id).is_some())
        .or_else(|| new.cues.last().map(|cue| cue.id))
}

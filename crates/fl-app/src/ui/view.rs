//! What the window knows of the show, and what follows from it.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use fl_control::Status;
use fl_engine::director::{EngineNotice, State, TimerState, VoiceState};
use fl_link::{
    Device, FileInfo, LinkNotice, ProjectionStatus, RemoteStatus, ShowView, Stamp, ToInterface,
};
use fl_model::{
    Config, Cue, CueId, CueKind, Media, Mode, Notice, Patch, Problem, Row, SceneId, Seen, Show,
    check,
};
use fl_store::SaveEvent;

/// How long an answer to the operator is shown, in seconds.
const ANSWER: f64 = 4.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Link {
    Starting,
    Ready,
    /// The engine died, and another one starts (P6).
    Lost,
    Failed(String),
}

/// Something that the engine said.
#[derive(Debug, Clone)]
pub struct News {
    pub id: u64,
    pub what: LinkNotice,
    /// When it stops being shown. `None`: when the operator closes it.
    until: Option<f64>,
}

/// What reading a file to its end found (R53).
#[derive(Debug, Clone, PartialEq)]
pub enum Damage {
    /// It ends before it says, in seconds.
    Short {
        secs: f64,
        says: f64,
    },
    Unreadable(String),
}

pub struct View {
    pub link: Link,
    /// That of the show.
    pub id: String,
    pub show: Arc<Show>,
    pub patch: Arc<Patch>,
    /// Whether an engine has said which show is open.
    pub known: bool,
    pub path: Option<PathBuf>,
    pub state: Arc<State>,
    pub files: HashMap<CueId, FileInfo>,
    /// How long the files that were read whole are, as each one was then.
    heard: HashMap<PathBuf, (Option<Stamp>, f64)>,
    /// Why each file failed when it was going to sound.
    pub failures: HashMap<CueId, String>,
    pub devices: Vec<Device>,
    /// What is heard from outside (R61).
    pub control: Status,
    /// The MIDI outputs that are connected (R135).
    pub midi_outputs: Vec<String>,
    /// How another device controls this one (R66).
    pub remote: RemoteStatus,
    /// Whether there is a screen for the pictures (R122).
    pub projection: ProjectionStatus,
    /// The other one that this device controls (R70). The show is that one's.
    pub controls: Option<String>,
    pub config: Config,
    pub saved: Option<String>,
    pub save_failed: Option<(PathBuf, String, Option<PathBuf>)>,
    pub news: Vec<News>,
    /// What would not work (R52).
    pub problems: Vec<Problem>,
    damaged: HashMap<PathBuf, Damage>,
    /// When a GO was ignored for being too close to another one (R5).
    pub too_soon: Option<f64>,
    /// As the engine has it, without what was just changed here.
    confirmed: Arc<Show>,
    next_news: u64,
}

/// A row that is not inside a folded scene.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shown<'a> {
    /// Among all the rows of the show, as the edits count them.
    pub index: usize,
    pub row: Row<'a>,
    /// How many scenes hold it.
    pub depth: u8,
    /// Of a folded scene or group.
    pub folded: Option<Folded>,
}

/// What a folded scene hides (U7).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Folded {
    pub cues: usize,
    pub standby: bool,
    pub sounding: bool,
}

impl Default for View {
    fn default() -> Self {
        let show = Arc::new(Show::new(""));
        Self {
            link: Link::Starting,
            id: String::new(),
            confirmed: show.clone(),
            show,
            patch: Arc::default(),
            known: false,
            path: None,
            state: Arc::default(),
            files: HashMap::new(),
            heard: HashMap::new(),
            failures: HashMap::new(),
            devices: Vec::new(),
            control: Status::default(),
            midi_outputs: Vec::new(),
            remote: RemoteStatus::default(),
            projection: ProjectionStatus::default(),
            controls: None,
            config: Config::default(),
            saved: None,
            save_failed: None,
            news: Vec::new(),
            problems: Vec::new(),
            damaged: HashMap::new(),
            too_soon: None,
            next_news: 0,
        }
    }
}

impl View {
    /// `clock`: the time of day, for what is saved.
    pub fn receive(&mut self, message: ToInterface, now: f64, clock: &str) {
        match message {
            ToInterface::Show(ShowView {
                id,
                show,
                patch,
                path,
            }) => {
                self.id = id;
                if path != self.path {
                    self.saved = None;
                    self.save_failed = None;
                }
                self.known = true;
                self.confirmed = show.clone();
                self.show = show;
                self.patch = patch;
                self.path = path;
                self.examine();
            }
            ToInterface::State(state) => {
                let lost = |state: &State| -> Vec<bool> {
                    state.outputs.iter().map(|output| output.lost).collect()
                };
                let same = state.media == self.state.media && lost(&state) == lost(&self.state);
                self.state = state;
                if !same {
                    self.examine();
                }
            }
            ToInterface::Files(files) => {
                self.files = files.into_iter().map(|file| (file.cue, file)).collect();
                self.examine();
            }
            ToInterface::Devices(devices) => self.devices = devices,
            ToInterface::Control(status) => self.control = status,
            ToInterface::Remote(status) => self.remote = status,
            ToInterface::Projection(status) => {
                self.projection = status;
                self.examine();
            }
            ToInterface::MidiOutputs(names) => {
                self.midi_outputs = names;
                self.examine();
            }
            ToInterface::Config(config) => self.set_config(*config),
            ToInterface::Notice(notice) => self.notice(notice, now, clock),
            // The window attends to these.
            ToInterface::Welcome
            | ToInterface::Refused(_)
            | ToInterface::Raise
            | ToInterface::Learnt(_)
            | ToInterface::Ping(_)
            | ToInterface::ConfirmClose
            | ToInterface::Bye(_) => {}
        }
    }

    fn notice(&mut self, what: LinkNotice, now: f64, clock: &str) {
        let answer = Some(now + ANSWER);
        let until = match &what {
            LinkNotice::Save(SaveEvent::Saved(_)) => {
                self.saved = Some(clock.get(..5).unwrap_or(clock).to_owned());
                self.save_failed = None;
                return;
            }
            LinkNotice::Save(SaveEvent::Failed { path, error, copy }) => {
                self.save_failed = Some((path.clone(), error.clone(), copy.clone()));
                return;
            }
            LinkNotice::Engine(EngineNotice::FileFailed { cue, error }) => {
                self.failures.insert(*cue, error.clone());
                return;
            }
            LinkNotice::Engine(EngineNotice::Show(notice)) => match notice {
                Notice::TooSoon => {
                    self.too_soon = Some(now);
                    return;
                }
                // One that a chain reached and left out (R44).
                Notice::Broken(cue) if Some(*cue) != self.state.standby => answer,
                // They are seen in the state, for as long as they last.
                Notice::Broken(_) | Notice::Loading(_) => return,
                Notice::CueSounding(_) | Notice::LastOutput | Notice::Locked => {
                    // The change was refused.
                    self.show = self.confirmed.clone();
                    answer
                }
                // It stays until somebody reads it.
                Notice::Missed(_) => None,
                Notice::EndOfList
                | Notice::NothingSounding(_)
                | Notice::TooManyVoices(_)
                | Notice::AtItsTime(_)
                | Notice::JustFired(_) => answer,
            },
            // It is in the state.
            LinkNotice::Engine(EngineNotice::DeviceLost { .. }) => return,
            LinkNotice::Engine(EngineNotice::DeviceBack { .. } | EngineNotice::Listen(_))
            | LinkNotice::Input { lost: false, .. }
            | LinkNotice::Destination { lost: false, .. }
            | LinkNotice::Device { .. }
            | LinkNotice::TooLate
            | LinkNotice::StillSounding => answer,
            LinkNotice::Engine(EngineNotice::NoRealtime { .. } | EngineNotice::NotSent { .. })
            | LinkNotice::Destination { lost: true, .. }
            | LinkNotice::NotOpened { .. }
            | LinkNotice::FromBackup(_)
            | LinkNotice::Input { lost: true, .. }
            | LinkNotice::OscRefused(_)
            | LinkNotice::NotSeen { .. }
            | LinkNotice::MaySleep
            | LinkNotice::SoundTaken
            | LinkNotice::AnotherEngine
            | LinkNotice::Refused(_)
            | LinkNotice::Repaired(_) => None,
        };
        self.news.retain(|news| news.what != what);
        self.next_news += 1;
        self.news.push(News {
            id: self.next_news,
            what,
            until,
        });
    }

    /// Forgets the answers that were shown long enough. Returns when the next
    /// one ends.
    pub fn expire(&mut self, now: f64) -> Option<f64> {
        self.news
            .retain(|news| news.until.is_none_or(|until| now < until));
        if self.too_soon.is_some_and(|at| now - at > 1.0) {
            self.too_soon = None;
        }
        let ends = self.news.iter().filter_map(|news| news.until);
        ends.chain(self.too_soon.map(|at| at + 1.0))
            .min_by(f64::total_cmp)
            .map(|until| (until - now).max(0.0))
    }

    /// Without an engine nothing sounds, and what was going to be known of
    /// it is not known.
    pub fn lose(&mut self, link: Link) {
        self.link = link;
        self.state = Arc::new(State {
            standby: self.state.standby,
            mode: self.state.mode,
            ..State::default()
        });
        self.show = self.confirmed.clone();
        self.too_soon = None;
    }

    /// Shows a change at once, before the engine confirms it, so that the
    /// next one starts from it.
    pub fn change_cue(&mut self, cue: &Cue) {
        let show = Arc::make_mut(&mut self.show);
        if let Some(old) = show.all_cues_mut().find(|old| old.id == cue.id) {
            *old = Arc::new(cue.clone());
        }
    }

    pub fn set_config(&mut self, config: Config) {
        self.config = config;
        self.examine();
    }

    /// Looks again at what would not work.
    fn examine(&mut self) {
        let lost = self.state.outputs.iter().filter(|output| output.lost);
        let lost: Vec<_> = lost.map(|output| output.output).collect();
        let ms = |cue| Some((self.length(cue)? * 1000.0).ceil() as u32);
        let seen = Seen {
            broken: &|cue| self.broken(cue).is_some(),
            damaged: &|cue| self.damage(cue).is_some(),
            channels: &|cue| self.channels(cue),
            length_ms: &ms,
            lost: &lost,
            screen: self.projection.on && !self.projection.lost,
            video: self.projection.video,
            folder: self.path.as_deref().and_then(Path::parent),
            control: &self.config.control,
            midi_outputs: &self.midi_outputs,
        };
        self.problems = check(&self.show, &self.patch, &seen);
    }

    /// How many things would fail in the show.
    pub fn fails(&self) -> usize {
        self.problems.iter().filter(|p| p.fails()).count()
    }

    pub fn damage(&self, cue: CueId) -> Option<&Damage> {
        self.damaged.get(self.show.cue(cue)?.source()?)
    }

    pub fn set_damage(&mut self, file: &Path, damage: Option<Damage>) {
        match damage {
            Some(damage) => self.damaged.insert(file.to_owned(), damage),
            None => self.damaged.remove(file),
        };
        self.examine();
    }

    pub fn forget_damage(&mut self) {
        self.damaged.clear();
        self.examine();
    }

    /// Whether the show cannot be changed (R51).
    pub fn is_locked(&self) -> bool {
        self.state.mode == Mode::Show || self.controls.is_some()
    }

    /// Whether the show runs, or may at any moment.
    pub fn is_active(&self) -> bool {
        self.is_locked() || !self.state.voices.is_empty() || !self.state.timers.is_empty()
    }

    pub fn voice(&self, cue: CueId) -> Option<&VoiceState> {
        self.state.voices.iter().find(|voice| voice.cue == cue)
    }

    /// The cue that is on the screen.
    pub fn projected(&self) -> Option<CueId> {
        Some(self.state.screen.shown.as_ref()?.cue)
    }

    /// The first time that something will fire it.
    /// Whether something sounds or waits that could be paused (R89).
    pub fn can_pause(&self) -> bool {
        let sounds = |v: &VoiceState| !v.paused && !v.stopping;
        self.state.voices.iter().any(sounds) || self.state.timers.iter().any(|t| !t.paused)
    }

    /// The cues that are paused, each one once.
    pub fn paused(&self) -> Vec<CueId> {
        let voices = self.state.voices.iter().filter(|v| v.paused && !v.stopping);
        let timers = self.state.timers.iter().filter(|timer| timer.paused);
        let mut cues = Vec::new();
        for cue in voices.map(|v| v.cue).chain(timers.map(|t| t.cue)) {
            if !cues.contains(&cue) {
                cues.push(cue);
            }
        }
        cues
    }

    /// How long until the standby cue enters by itself (U26).
    pub fn enters_in(&self) -> Option<f64> {
        let after = self.state.entering?.after;
        let voice = self
            .state
            .voices
            .iter()
            .find(|voice| voice.voice == after)?;
        let (_, end) = self.span(voice.cue)?;
        Some((end - voice.position_secs).max(0.0))
    }

    /// Whether it sounds or is about to, or something of it if it is a group.
    pub fn goes(&self, cue: CueId) -> bool {
        let is_on = |cue| self.voice(cue).is_some() || self.timer(cue).is_some();
        is_on(cue) || self.show.members(cue).iter().any(|(cue, _)| is_on(*cue))
    }

    pub fn timer(&self, cue: CueId) -> Option<&TimerState> {
        self.state.timers.iter().find(|timer| timer.cue == cue)
    }

    /// Whether a cue can be played from its row, and moved (R32).
    pub fn rehearses(&self) -> bool {
        self.link == Link::Ready && self.state.mode == Mode::Rehearsal
    }

    /// How many channels its file has.
    pub fn channels(&self, cue: CueId) -> Option<u16> {
        self.files.get(&cue)?.channels
    }

    pub fn length(&self, cue: CueId) -> Option<f64> {
        let file = self.files.get(&cue)?;
        file.secs.or_else(|| {
            let (stamp, secs) = self.heard.get(self.show.cue(cue)?.source()?)?;
            (*stamp == file.stamp).then_some(*secs)
        })
    }

    /// How long a file is, as it was read whole: some do not say it (U45).
    pub fn hear(&mut self, file: PathBuf, stamp: Option<Stamp>, secs: f64) {
        let heard = Some((stamp, secs));
        if self.heard.insert(file, (stamp, secs)) != heard {
            self.examine();
        }
    }

    /// Where in its file it starts and ends, in seconds.
    pub fn span(&self, cue: CueId) -> Option<(f64, f64)> {
        let length = self.length(cue)?;
        let CueKind::Audio(audio) = &self.show.cue(cue)?.kind else {
            return None;
        };
        let part = audio.part.valid(Some((length * 1000.0).ceil() as u32));
        let secs = |ms: u32| f64::from(ms) / 1000.0;
        Some((secs(part.from_ms), part.to_ms.map_or(length, secs)))
    }

    fn media(&self, cue: CueId) -> Option<Media> {
        let of_cue = self.state.media.iter().find(|(id, _)| *id == cue);
        of_cue.map(|(_, media)| *media)
    }

    /// Why a cue cannot sound.
    pub fn broken(&self, cue: CueId) -> Option<&str> {
        let looked = self.files.get(&cue).and_then(|file| file.error.as_deref());
        let failed = self.failures.get(&cue).map(String::as_str);
        match self.media(cue) {
            Some(Media::Ready) => None,
            Some(Media::Broken) => Some(looked.or(failed).unwrap_or_default()),
            Some(Media::Loading) | None => looked,
        }
    }

    pub fn standby(&self) -> Option<&Cue> {
        self.show.cue(self.state.standby?)
    }

    /// Whether GO would do nothing with the standby cue (U8).
    pub fn go_is_off(&self) -> bool {
        self.link != Link::Ready
            || self
                .standby()
                .is_none_or(|cue| self.broken(cue.id).is_some())
    }

    /// A cue in few words: its number, or its name.
    pub fn short_name(&self, cue: CueId) -> Option<String> {
        let cue = self.show.cue(cue)?;
        Some(if cue.number.is_empty() {
            name_of(cue)
        } else {
            cue.number.clone()
        })
    }
}

/// What the operator folded.
#[derive(Debug, Clone, Default)]
pub struct Folds {
    pub scenes: HashSet<SceneId>,
    pub groups: HashSet<CueId>,
}

/// The rows to draw, and what the folded scenes hide.
pub fn shown<'a>(show: &'a Show, state: &State, folded: &Folds) -> Vec<Shown<'a>> {
    let mut shown: Vec<Shown<'a>> = Vec::new();
    let sounding: HashSet<CueId> = state.voices.iter().map(|v| v.cue).collect();
    // The place in `shown` and the level of the folded scene that holds
    // the row.
    let mut hiding: Option<(usize, u8)> = None;
    // The same of a group, with how many hold what it has inside.
    let mut inside: Option<(usize, usize)> = None;
    let blocks = match folded.groups.is_empty() {
        true => Vec::new(),
        false => show.blocks(),
    };
    let mut depth = 0;
    for (index, row) in show.rows().enumerate() {
        let held = blocks.get(index).map_or(0, |(held, _)| *held);
        if inside.is_some_and(|(_, level)| held <= level) {
            inside = None;
        }
        if let Row::Scene(scene) = row
            && hiding.is_some_and(|(_, level)| scene.depth <= level)
        {
            hiding = None;
        }
        if let Some(title) = hiding
            .map(|(title, _)| title)
            .or(inside.map(|(title, _)| title))
        {
            let hides = shown.get_mut(title).and_then(|row| row.folded.as_mut());
            if let (Some(hides), Row::Cue(cue)) = (hides, row) {
                hides.cues += 1;
                hides.standby |= state.standby == Some(cue.id);
                hides.sounding |= sounding.contains(&cue.id);
            }
            continue;
        }
        let mut hides = None;
        let own = match row {
            Row::Scene(scene) => {
                depth = scene.depth.saturating_add(1);
                if folded.scenes.contains(&scene.id) {
                    hiding = Some((shown.len(), scene.depth));
                    hides = Some(Folded::default());
                }
                scene.depth
            }
            Row::Cue(cue) => {
                let next = blocks.get(index + 1).map_or(0, |(held, _)| *held);
                if next > held && folded.groups.contains(&cue.id) {
                    inside = Some((shown.len(), held));
                    hides = Some(Folded::default());
                }
                depth
            }
        };
        shown.push(Shown {
            index,
            row,
            depth: own,
            folded: hides,
        });
    }
    shown
}

/// The name of a cue, or that of its file.
pub fn name_of(cue: &Cue) -> String {
    let file = || {
        let stem = cue.source().and_then(|file| file.file_stem());
        stem.map(|stem| stem.to_string_lossy().into_owned())
    };
    if cue.name.is_empty() {
        file().unwrap_or_default()
    } else {
        cue.name.clone()
    }
}

/// The number and the name of a cue.
pub fn full_name(cue: &Cue) -> String {
    let name = name_of(cue);
    if cue.number.is_empty() {
        name
    } else {
        format!("{} {name}", cue.number).trim_end().to_owned()
    }
}

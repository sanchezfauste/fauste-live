//! The show while it runs: GO, the standby cue, the voices and undo.

use std::collections::{HashMap, VecDeque};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::{
    AudioCue, Config, CueId, CueKind, Curve, Edit, FadeCue, Level, Send, Show, StopCue, StopTarget,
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
    /// Only GO.
    Show,
}

/// What the operator does.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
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
    /// Takes a cue that sounds to a moment of its file (R34).
    Seek {
        cue: CueId,
        secs: f64,
    },
    SetMode(Mode),
    /// The loop of a cue that sounds ends with the pass in progress (R38).
    LeaveLoop(CueId),
    Panic,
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
}

/// What the engine must do. A cut (`fade_ms: 0`) has a de-click.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Start {
        voice: VoiceId,
        cue: CueId,
        level: Level,
        sends: Vec<Send>,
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
    /// The pass in progress is the last one.
    LeaveLoop {
        voice: VoiceId,
    },
    SilenceAll,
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
    /// When a stop in progress ends. A voice with it never comes back.
    pub stops_at: Option<Duration>,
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
    next_voice: u64,
    last_go: Option<Duration>,
    /// When a **Fade stop all** in progress ends (R11).
    stop_all_until: Option<Duration>,
    undo: VecDeque<Show>,
    redo: Vec<Show>,
    /// The cue whose levels changed last, and when (R16).
    turning: Option<(CueId, Duration)>,
}

impl Live {
    /// Opens a show. Nothing sounds (R14).
    pub fn new(show: Show, standby: Option<CueId>) -> Self {
        let standby = standby
            .filter(|id| show.cue(*id).is_some())
            .or_else(|| show.cues.first().map(|cue| cue.id));
        Self {
            show,
            standby,
            waiting: None,
            mode: Mode::default(),
            asked: None,
            last_press: None,
            media: HashMap::new(),
            voices: Vec::new(),
            next_voice: 1,
            last_go: None,
            stop_all_until: None,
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
        self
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

    /// Fade and stop cues need no file. An audio cue is loading until the
    /// engine says otherwise.
    pub fn media(&self, id: CueId) -> Media {
        match self.show.cue(id).map(|cue| &cue.kind) {
            Some(CueKind::Fade(_) | CueKind::Stop(_) | CueKind::Leave(_)) => Media::Ready,
            Some(CueKind::Audio(_)) => self.media.get(&id).copied().unwrap_or(Media::Loading),
            None => Media::Broken,
        }
    }

    pub fn apply(&mut self, command: Command, now: Duration, config: &Config) -> Vec<Action> {
        match command {
            // A held key counts once (R5).
            Command::Go { repeat: true } => Vec::new(),
            Command::Go { repeat: false } => self.go(now, config),
            Command::Standby(id) => {
                if self.show.cue(id).is_some() {
                    self.set_standby(id);
                }
                Vec::new()
            }
            Command::StandbyNext => {
                if let Some(next) = self.standby.and_then(|id| self.show.next_after(id)) {
                    self.set_standby(next);
                }
                Vec::new()
            }
            Command::StandbyPrevious => {
                let position = self.standby.and_then(|id| self.show.position(id));
                let previous = position.unwrap_or(self.show.cues.len()).checked_sub(1);
                if let Some(cue) = previous.and_then(|index| self.show.cues.get(index)) {
                    self.set_standby(cue.id);
                }
                Vec::new()
            }
            Command::FadeStopAll => self.fade_stop_all(now, config),
            Command::StopCue(id) => self.stop_cue(id, now, config),
            Command::Play(id) => self.play(id, now, config),
            Command::Seek { cue, secs } => self.seek(cue, secs),
            Command::SetMode(mode) => {
                self.mode = mode;
                if mode == Mode::Show {
                    self.asked = None;
                }
                Vec::new()
            }
            Command::LeaveLoop(id) => self.leave_loop(id).into_iter().collect(),
            Command::Panic => self.panic(),
            Command::Edit(edit) => self.edit(edit, now, config),
            Command::Undo => self.undo(),
            Command::Redo => self.redo(),
        }
    }

    pub fn on_event(&mut self, event: Event, now: Duration, config: &Config) -> Vec<Action> {
        let (id, media) = match event {
            Event::VoiceEnded(voice) => {
                self.voices.retain(|v| v.id != voice);
                return Vec::new();
            }
            Event::MediaReady(id) => (id, Media::Ready),
            Event::MediaLoading(id) => (id, Media::Loading),
            Event::MediaBroken(id) => (id, Media::Broken),
        };
        if self.show.cue(id).is_none() {
            return Vec::new();
        }
        self.media.insert(id, media);
        let (is_go, is_play) = (self.waiting == Some(id), self.asked == Some(id));
        if media == Media::Loading || !(is_go || is_play) {
            return Vec::new();
        }
        if is_go {
            self.waiting = None;
        }
        if is_play {
            self.asked = None;
        }
        if media == Media::Broken {
            return vec![Action::Notice(Notice::Broken(id))];
        }
        // Asked for in both ways it sounds once.
        if is_go {
            self.fire(id, now, config)
        } else {
            self.act(id, now, config).unwrap_or_else(|refused| refused)
        }
    }

    fn set_standby(&mut self, id: CueId) {
        if self.standby != Some(id) {
            self.waiting = None;
        }
        self.standby = Some(id);
    }

    fn go(&mut self, now: Duration, config: &Config) -> Vec<Action> {
        let interval = Duration::from_millis(config.go.min_interval_ms.into());
        let notice = |notice| vec![Action::Notice(notice)];
        if self
            .last_go
            .is_some_and(|last| now.saturating_sub(last) < interval)
        {
            return notice(Notice::TooSoon);
        }
        let Some(id) = self.standby else {
            return notice(Notice::EndOfList);
        };
        match self.media(id) {
            // Both keep the standby, so that an operator who hears nothing
            // and insists never fires the next cue (R7, R8).
            Media::Broken => notice(Notice::Broken(id)),
            Media::Loading => {
                self.waiting = Some(id);
                notice(Notice::Loading(id))
            }
            Media::Ready => self.fire(id, now, config),
        }
    }

    fn play(&mut self, id: CueId, now: Duration, config: &Config) -> Vec<Action> {
        let interval = Duration::from_millis(config.go.min_interval_ms.into());
        let hurried = self
            .last_press
            .is_some_and(|(cue, last)| cue == id && now.saturating_sub(last) < interval);
        if self.mode == Mode::Show || self.show.cue(id).is_none() || hurried {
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
            Media::Ready => self.act(id, now, config).unwrap_or_else(|refused| refused),
        }
    }

    fn seek(&self, id: CueId, secs: f64) -> Vec<Action> {
        if self.mode == Mode::Show || !secs.is_finite() {
            return Vec::new();
        }
        let of_cue = |voice: &&Voice| voice.cue == id && voice.stops_at.is_none();
        let voice = self.voices.iter().find(of_cue);
        let seek = |voice: &Voice| Action::Seek {
            voice: voice.id,
            secs: secs.max(0.0),
        };
        voice.map(seek).into_iter().collect()
    }

    /// Fires the standby cue and moves the standby on (R4).
    fn fire(&mut self, id: CueId, now: Duration, config: &Config) -> Vec<Action> {
        let actions = match self.act(id, now, config) {
            Ok(actions) => actions,
            Err(refused) => return refused,
        };
        // From the moment it sounds, also for a cue that had to load: the
        // operator may be insisting right then.
        self.last_go = Some(now);
        self.standby = self.show.next_after(id);
        actions
    }

    /// Does what a cue says. `Err`: it could not, and why.
    fn act(
        &mut self,
        id: CueId,
        now: Duration,
        config: &Config,
    ) -> Result<Vec<Action>, Vec<Action>> {
        let Some(kind) = self.show.cue(id).map(|cue| cue.kind.clone()) else {
            return Err(Vec::new());
        };
        Ok(match kind {
            CueKind::Audio(audio) => self
                .start(id, audio, now, config)
                .ok_or_else(|| vec![Action::Notice(Notice::TooManyVoices(id))])?,
            CueKind::Fade(fade) => self.fade(id, &fade),
            CueKind::Stop(stop) => self.stop(id, stop, now),
            CueKind::Leave(leave) => {
                let left = self.leave_loop(leave.target);
                vec![left.unwrap_or(Action::Notice(Notice::NothingSounding(id)))]
            }
        })
    }

    /// `None` when there is no room for another voice (R9).
    fn start(
        &mut self,
        id: CueId,
        audio: AudioCue,
        now: Duration,
        config: &Config,
    ) -> Option<Vec<Action>> {
        let same = |voice: &Voice| voice.cue == id;
        let others = self.voices.iter().filter(|voice| !same(voice)).count();
        if others >= usize::try_from(config.engine.max_voices).unwrap_or(usize::MAX) {
            return None;
        }
        let mut actions = Vec::new();
        for voice in self.voices.extract_if(.., |voice| same(voice)) {
            // A voice already on a cut needs no other.
            if voice.stops_at.is_none_or(|end| end > now) {
                actions.push(Action::Stop {
                    voice: voice.id,
                    fade_ms: 0,
                });
            }
        }
        let voice = VoiceId(self.next_voice);
        self.next_voice += 1;
        self.voices.push(Voice {
            id: voice,
            cue: id,
            level: audio.level,
            sends: audio.sends.clone(),
            stops_at: None,
        });
        actions.push(Action::Start {
            voice,
            cue: id,
            level: audio.level,
            sends: audio.sends,
        });
        Some(actions)
    }

    fn fade(&mut self, id: CueId, fade: &FadeCue) -> Vec<Action> {
        let target = |voice: &&mut Voice| voice.cue == fade.target && voice.stops_at.is_none();
        let Some(voice) = self.voices.iter_mut().find(target) else {
            return vec![Action::Notice(Notice::NothingSounding(id))];
        };
        voice.level = fade.level;
        vec![Action::Fade {
            voice: voice.id,
            to: fade.level,
            duration_ms: fade.duration_ms,
            curve: fade.curve,
            stop: fade.stop_target,
        }]
    }

    fn stop(&mut self, id: CueId, stop: StopCue, now: Duration) -> Vec<Action> {
        let reached = |voice: &Voice| match stop.target {
            StopTarget::Cue(target) => voice.cue == target,
            StopTarget::All => true,
        };
        if !self.voices.iter().any(reached) {
            return vec![Action::Notice(Notice::NothingSounding(id))];
        }
        self.stop_voices(reached, stop.fade_ms, now)
    }

    /// Stops the voices that `reached` chooses, except those that a stop in
    /// progress ends sooner.
    fn stop_voices(
        &mut self,
        reached: impl Fn(&Voice) -> bool,
        fade_ms: u32,
        now: Duration,
    ) -> Vec<Action> {
        let end = now + Duration::from_millis(fade_ms.into());
        let mut actions = Vec::new();
        for voice in self.voices.iter_mut().filter(|voice| reached(voice)) {
            if voice.stops_at.is_none_or(|current| end < current) {
                voice.stops_at = Some(end);
                actions.push(Action::Stop {
                    voice: voice.id,
                    fade_ms,
                });
            }
        }
        actions
    }

    fn fade_stop_all(&mut self, now: Duration, config: &Config) -> Vec<Action> {
        self.waiting = None;
        self.asked = None;
        if self.voices.is_empty() {
            return Vec::new();
        }
        if self.stop_all_until.is_some_and(|end| now < end) {
            return self.panic();
        }
        let fade_ms = config.stop.fade_ms;
        self.stop_all_until = Some(now + Duration::from_millis(fade_ms.into()));
        self.stop_voices(|_| true, fade_ms, now)
    }

    /// `None` when the cue does not sound.
    fn leave_loop(&self, id: CueId) -> Option<Action> {
        let of_cue = |voice: &&Voice| voice.cue == id && voice.stops_at.is_none();
        let voice = self.voices.iter().find(of_cue)?;
        Some(Action::LeaveLoop { voice: voice.id })
    }

    fn stop_cue(&mut self, id: CueId, now: Duration, config: &Config) -> Vec<Action> {
        self.asked = self.asked.filter(|asked| *asked != id);
        self.last_press = Some((id, now));
        let mut of_cue = self.voices.iter().filter(|voice| voice.cue == id);
        let again = of_cue.any(|voice| voice.stops_at.is_some());
        let fade_ms = if again { 0 } else { config.stop.fade_ms };
        self.stop_voices(|voice| voice.cue == id, fade_ms, now)
    }

    fn panic(&mut self) -> Vec<Action> {
        self.waiting = None;
        self.asked = None;
        self.stop_all_until = None;
        self.voices.clear();
        vec![Action::SilenceAll]
    }

    fn edit(&mut self, edit: Edit, now: Duration, config: &Config) -> Vec<Action> {
        let turned = match &edit {
            Edit::UpdateCue(new) => self.show.cue(new.id).filter(|old| old.only_levels(new)),
            _ => None,
        };
        let turned = turned.map(|cue| cue.id);
        let mut new = self.show.clone();
        edit.apply(&mut new);
        if new.same_content(&self.show) {
            return Vec::new();
        }
        match self.replace(new) {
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
        let same_file = |id: CueId| {
            let now = file(&self.show, id);
            now.is_some() && now == file(&old, id)
        };
        self.media.retain(|id, _| same_file(*id));
        self.waiting = self.waiting.filter(|id| same_file(*id));
        self.asked = self.asked.filter(|id| same_file(*id));
        self.standby = match self.standby {
            Some(id) => still_there(id, &old, &self.show),
            None if old.cues.is_empty() => self.show.cues.first().map(|cue| cue.id),
            None => None,
        };
        let actions = self.update_voices(&old);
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
            // A level that only a fade moved stays where it is.
            if before.level != after.level {
                voice.level = after.level;
            }
            voice.sends = after.sends;
            actions.push(Action::SetLevels {
                voice: voice.id,
                level: voice.level,
                sends: voice.sends.clone(),
            });
        }
        actions
    }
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
